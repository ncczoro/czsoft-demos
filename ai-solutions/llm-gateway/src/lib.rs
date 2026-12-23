//! One door to models for a whole company (AI solution 44).
//!
//! Every team calls models through the gateway instead of holding its own keys. The gateway
//! applies the company's rules before a request leaves: which models a team may use (HR's requests
//! stay on the local model), the monthly budget (a request that could overrun it is refused up
//! front), the largest prompt allowed, and masking of personal data with reversible tokens (from
//! pii-redactor). Identical requests are answered from a cache. The audit log records who, which
//! model, how many tokens, what it cost and which rules applied — never the prompt or the answer.

use czai::llm::{Effort, Error, Llm, Request};
use pii_redactor::{Recognisers, redact, restore};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};

/// Price per million tokens in US dollars: (input, output). Local models cost nothing per token.
pub fn price(model: &str) -> (f64, f64) {
    match model {
        "claude-opus-5-5" => (4.0, 20.0),
        "claude-sonnet-5-5" => (2.0, 10.0),
        "claude-haiku-5-5" => (0.10, 0.50),
        _ => (0.0, 0.0),
    }
}

/// Exchange rate used for budgets. A setting, not a market rate: update it monthly.
pub const VND_PER_USD: f64 = 26_000.0;

/// The local model's name in team rules.
pub const LOCAL: &str = "local";

/// Rough token count: about three bytes of UTF-8 per token for mixed Vietnamese and English.
pub fn tokens(text: &str) -> u64 {
    (text.len() as u64).div_ceil(3)
}

pub fn cost_vnd(model: &str, input: u64, output: u64) -> f64 {
    let (i, o) = price(model);
    (input as f64 * i + output as f64 * o) / 1e6 * VND_PER_USD
}

#[derive(Clone, Debug)]
pub struct Team {
    pub name: &'static str,
    /// Models the team may use; the first is used when a request asks for one it may not.
    pub models: &'static [&'static str],
    pub monthly_budget_vnd: f64,
    /// Requests for other models are sent to the first allowed model instead of refused.
    pub reroute: bool,
}

pub const TEAMS: [Team; 5] = [
    Team {
        name: "sales",
        models: &[LOCAL, "claude-haiku-5-5", "claude-opus-5-5"],
        monthly_budget_vnd: 2_000_000.0,
        reroute: false,
    },
    Team {
        name: "support",
        models: &[LOCAL, "claude-haiku-5-5"],
        monthly_budget_vnd: 500_000.0,
        reroute: true,
    },
    Team {
        name: "hr",
        models: &[LOCAL],
        monthly_budget_vnd: 0.0,
        reroute: true,
    },
    Team {
        name: "finance",
        models: &["claude-opus-5-5", LOCAL],
        monthly_budget_vnd: 3_000_000.0,
        reroute: false,
    },
    Team {
        name: "marketing",
        models: &["claude-opus-5-5"],
        monthly_budget_vnd: 1_000.0,
        reroute: false,
    },
];

/// Prompts above this many tokens are refused: paste the relevant part, not the whole file.
pub const MAX_INPUT_TOKENS: u64 = 20_000;

pub struct Call<'a> {
    pub team: &'a str,
    pub user: &'a str,
    pub model: &'a str,
    pub system: &'a str,
    pub prompt: &'a str,
    pub max_tokens: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Reply {
    Answer {
        text: String,
        model: String,
        cached: bool,
        cost_vnd: f64,
    },
    Refused(String),
}

/// A model behind the gateway, or a stand-in that records what would have been sent.
pub enum Backend {
    Live(Box<dyn Llm>),
    /// No credentials here: estimate tokens and cost, call nothing.
    DryRun,
}

pub struct Gateway {
    pub backends: HashMap<String, Backend>,
    pub spent: BTreeMap<String, f64>,
    pub audit: Vec<Value>,
    cache: HashMap<u64, String>,
    recognisers: Recognisers,
    salt: u64,
}

/// FNV-1a: a short, stable fingerprint. Not for passwords.
pub fn fingerprint(parts: &[&str], salt: u64) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ salt;
    for part in parts {
        for b in part.bytes().chain([0xff]) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

impl Gateway {
    pub fn new(backends: HashMap<String, Backend>, salt: u64) -> Self {
        Gateway {
            backends,
            spent: BTreeMap::new(),
            audit: Vec::new(),
            cache: HashMap::new(),
            recognisers: Recognisers::new(),
            salt,
        }
    }

    fn log(&mut self, call: &Call, model: &str, decision: &str, extra: Map<String, Value>) {
        let mut entry = json!({
            "seq": self.audit.len() + 1,
            "team": call.team,
            "user": format!("{:016x}", fingerprint(&[call.user], self.salt)),
            "asked_for": call.model,
            "model": model,
            "decision": decision,
        });
        for (k, v) in extra {
            entry[k] = v;
        }
        self.audit.push(entry);
    }

    pub fn handle(&mut self, call: &Call) -> Reply {
        let Some(team) = TEAMS.iter().find(|t| t.name == call.team) else {
            self.log(
                call,
                "-",
                "refused",
                Map::from_iter([("reason".into(), json!("unknown team"))]),
            );
            return Reply::Refused("Unknown team: ask IT to register it.".into());
        };
        let mut notes = Vec::new();
        let model = if team.models.contains(&call.model) {
            call.model.to_string()
        } else if team.reroute {
            notes.push(format!(
                "{} may not use {}; sent to {}",
                team.name, call.model, team.models[0]
            ));
            team.models[0].to_string()
        } else {
            let reason = format!("{} may not use {}", team.name, call.model);
            self.log(
                call,
                "-",
                "refused",
                Map::from_iter([("reason".into(), json!(reason))]),
            );
            return Reply::Refused(format!("Your team may use: {}.", team.models.join(", ")));
        };
        // Mask personal data before anything leaves, local or not: the log and cache see only tokens.
        let masked = redact(&self.recognisers, call.prompt);
        let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
        for token in masked.table.keys() {
            let kind = token
                .trim_matches(['[', ']'])
                .split('_')
                .next()
                .unwrap_or("")
                .to_string();
            *kinds.entry(kind).or_default() += 1;
        }
        let input = tokens(call.system) + tokens(&masked.text);
        let mut extra = Map::from_iter([
            ("input_tokens".into(), json!(input)),
            ("masked".into(), json!(kinds)),
        ]);
        if !notes.is_empty() {
            extra.insert("rerouted".into(), json!(notes.join("; ")));
        }
        if input > MAX_INPUT_TOKENS {
            extra.insert(
                "reason".into(),
                json!(format!(
                    "prompt of {input} tokens, limit {MAX_INPUT_TOKENS}"
                )),
            );
            self.log(call, &model, "refused", extra);
            return Reply::Refused(format!(
                "The prompt is about {input} tokens; the limit is {MAX_INPUT_TOKENS}. Send the relevant part."
            ));
        }
        // Per team, so one team's questions are never answered from another team's history.
        let key = fingerprint(&[team.name, &model, call.system, &masked.text], self.salt);
        if let Some(text) = self.cache.get(&key).cloned() {
            let (restored, _) = restore(&text, &masked.table);
            extra.insert("cost_vnd".into(), json!(0.0));
            self.log(call, &model, "cached", extra);
            return Reply::Answer {
                text: restored,
                model,
                cached: true,
                cost_vnd: 0.0,
            };
        }
        // Refuse up front if the worst case (all max_tokens used) would overrun the budget.
        let spent = self.spent.get(team.name).copied().unwrap_or(0.0);
        let worst = cost_vnd(&model, input, u64::from(call.max_tokens));
        if worst > 0.0 && spent + worst > team.monthly_budget_vnd {
            extra.insert(
                "reason".into(),
                json!(format!(
                    "worst case {:.0} đ, {:.0} đ left",
                    worst,
                    team.monthly_budget_vnd - spent
                )),
            );
            self.log(call, &model, "refused", extra);
            return Reply::Refused(format!(
                "This request could cost up to {:.0} đ and the team has {:.0} đ left this month. Ask for a smaller answer (max_tokens) or a budget increase.",
                worst,
                team.monthly_budget_vnd - spent
            ));
        }
        let request = Request {
            max_tokens: call.max_tokens,
            ..Request::new(call.system)
                .user(masked.text.clone())
                .effort(Effort::Low)
        };
        let (answer, dry_run) = match self.backends.get(&model) {
            Some(Backend::Live(llm)) => match llm.complete(&request) {
                Ok(r) => (r.text(), false),
                Err(e) => {
                    extra.insert(
                        "reason".into(),
                        json!(format!("model error: {}", error_kind(&e))),
                    );
                    self.log(call, &model, "failed", extra);
                    return Reply::Refused("The model did not answer; try again later.".into());
                }
            },
            Some(Backend::DryRun) => (
                format!("[dry run: {model} was not called; no credentials on this machine]"),
                true,
            ),
            None => {
                extra.insert("reason".into(), json!("no backend configured"));
                self.log(call, &model, "failed", extra);
                return Reply::Refused(format!("{model} is not set up on this gateway."));
            }
        };
        // A dry run is charged the worst case, so the budget figures stay on the safe side.
        let output = if dry_run {
            u64::from(call.max_tokens)
        } else {
            tokens(&answer)
        };
        let cost = cost_vnd(&model, input, output);
        *self.spent.entry(team.name.to_string()).or_default() += cost;
        let (restored, unknown) = restore(&answer, &masked.table);
        extra.insert("output_tokens".into(), json!(output));
        extra.insert("cost_vnd".into(), json!((cost * 100.0).round() / 100.0));
        extra.insert("unknown_tokens_in_answer".into(), json!(unknown.len()));
        if dry_run {
            extra.insert("dry_run".into(), json!(true));
        } else {
            self.cache.insert(key, answer);
        }
        self.log(call, &model, "answered", extra);
        Reply::Answer {
            text: restored,
            model,
            cached: false,
            cost_vnd: cost,
        }
    }

    /// The audit log as JSON lines.
    pub fn audit_jsonl(&self) -> String {
        self.audit
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// The kind of error, without any text that could contain the prompt.
fn error_kind(e: &Error) -> &'static str {
    match e {
        Error::NoModel(_) => "no model",
        Error::Invalid(_) => "invalid answer",
        _ => "request failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::{Block, Response, Scripted, Stop};
    use std::cell::RefCell;
    use std::rc::Rc;

    fn gateway(local: Scripted) -> Gateway {
        let mut backends = HashMap::new();
        backends.insert(LOCAL.to_string(), Backend::Live(Box::new(local)));
        backends.insert("claude-opus-5-5".to_string(), Backend::DryRun);
        backends.insert("claude-haiku-5-5".to_string(), Backend::DryRun);
        Gateway::new(backends, 7)
    }

    fn call<'a>(team: &'a str, model: &'a str, prompt: &'a str) -> Call<'a> {
        Call {
            team,
            user: "nv001",
            model,
            system: "Trả lời ngắn.",
            prompt,
            max_tokens: 500,
        }
    }

    #[test]
    fn personal_data_is_masked_on_the_way_out_and_restored_on_the_way_back() {
        let local = Scripted::new().text("Đã ghi nhận, sẽ gọi lại [PHONE_1] cho [NAME_1].");
        let mut g = gateway(local);
        let reply = g.handle(&call(
            "support",
            LOCAL,
            "Chị Trần Thu Hà, SĐT 0900 000 345, giao trễ.",
        ));
        let Reply::Answer { text, .. } = reply else {
            panic!("{reply:?}")
        };
        assert_eq!(
            text,
            "Đã ghi nhận, sẽ gọi lại 0900 000 345 cho Trần Thu Hà."
        );
        assert_eq!(g.audit[0]["masked"], json!({"NAME": 1, "PHONE": 1}));
    }

    /// Records what reached the model.
    struct Spy(Rc<RefCell<Vec<String>>>);

    impl Llm for Spy {
        fn complete(&self, request: &Request) -> Result<Response, Error> {
            self.0.borrow_mut().push(request.user_text());
            Ok(Response {
                blocks: vec![Block::Text("ok".into())],
                stop: Stop::EndTurn,
                raw_content: json!([]),
                model: "spy".into(),
            })
        }
        fn label(&self) -> String {
            "spy".into()
        }
    }

    #[test]
    fn neither_the_model_nor_the_log_sees_the_personal_data() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let backends = HashMap::from([(
            LOCAL.to_string(),
            Backend::Live(Box::new(Spy(seen.clone()))),
        )]);
        let mut g = Gateway::new(backends, 7);
        g.handle(&call(
            "support",
            LOCAL,
            "Anh Lê Minh gọi từ 0900 000 123, email minh@example.com.",
        ));
        let sent = seen.borrow().join(" ");
        assert_eq!(
            sent.trim(),
            "Anh [NAME_1] gọi từ [PHONE_1], email [EMAIL_1]."
        );
        let log = g.audit_jsonl();
        assert!(!log.contains("0900") && !log.contains("Minh") && !log.contains("example.com"));
    }

    #[test]
    fn hr_stays_local_and_other_teams_are_refused_models_they_may_not_use() {
        let mut g = gateway(Scripted::new().text("Bản tóm tắt."));
        let Reply::Answer { model, .. } =
            g.handle(&call("hr", "claude-opus-5-5", "Tóm tắt đánh giá thử việc."))
        else {
            panic!()
        };
        assert_eq!(model, LOCAL);
        assert!(
            g.audit[0]["rerouted"]
                .as_str()
                .unwrap()
                .contains("hr may not use claude-opus-5-5")
        );
        assert!(matches!(
            g.handle(&call("marketing", LOCAL, "x")),
            Reply::Refused(_)
        ));
        assert!(matches!(
            g.handle(&call("nobody", LOCAL, "x")),
            Reply::Refused(_)
        ));
    }

    #[test]
    fn a_request_that_could_overrun_the_budget_is_refused_before_calling() {
        let mut g = gateway(Scripted::new());
        // Marketing has 1.000 đ; 500 output tokens of Opus cost about 260 đ, 4.000 tokens about 2.080 đ.
        let mut c = call(
            "marketing",
            "claude-opus-5-5",
            "Viết 3 tiêu đề quảng cáo Tết.",
        );
        c.max_tokens = 4_000;
        assert!(matches!(g.handle(&c), Reply::Refused(m) if m.contains("could cost up to")));
        c.max_tokens = 500;
        assert!(matches!(g.handle(&c), Reply::Answer { .. }));
        assert!(g.spent["marketing"] > 0.0);
    }

    #[test]
    fn identical_requests_are_answered_from_the_cache() {
        let local = Scripted::new().text("Chào mừng bạn!");
        let mut g = gateway(local);
        let first = g.handle(&call("sales", LOCAL, "Viết lời chào khách mới."));
        let second = g.handle(&call("sales", LOCAL, "Viết lời chào khách mới."));
        assert!(matches!(first, Reply::Answer { cached: false, .. }));
        assert!(
            matches!(second, Reply::Answer { cached: true, .. }),
            "the scripted model has only one answer"
        );
        assert_eq!(g.audit[1]["decision"], "cached");
    }

    #[test]
    fn the_cache_answers_the_same_question_about_another_customer_with_their_details() {
        let mut g =
            gateway(Scripted::new().text("Xin lỗi [NAME_1], đơn sẽ giao trước 17 giờ mai."));
        let a = g.handle(&call(
            "support",
            LOCAL,
            "Soạn tin xin lỗi chị Hồ Thu Mẫu vì giao trễ.",
        ));
        let b = g.handle(&call(
            "support",
            LOCAL,
            "Soạn tin xin lỗi chị Đỗ Lan Mẫu vì giao trễ.",
        ));
        assert!(
            matches!(a, Reply::Answer { ref text, cached: false, .. } if text.contains("Hồ Thu Mẫu"))
        );
        assert!(
            matches!(b, Reply::Answer { ref text, cached: true, .. } if text.contains("Đỗ Lan Mẫu") && !text.contains("Hồ"))
        );
        // Another team has its own cache: this reaches the model, which has no answer left.
        let c = g.handle(&call(
            "sales",
            LOCAL,
            "Soạn tin xin lỗi chị Đỗ Lan Mẫu vì giao trễ.",
        ));
        assert!(matches!(c, Reply::Refused(_)));
        assert_eq!(g.audit[2]["decision"], "failed");
    }

    #[test]
    fn huge_prompts_are_refused_and_the_log_never_holds_content() {
        let mut g = gateway(Scripted::new().text("ok"));
        let huge = "báo cáo ".repeat(10_000);
        assert!(
            matches!(g.handle(&call("sales", LOCAL, &huge)), Reply::Refused(m) if m.contains("limit"))
        );
        g.handle(&call(
            "sales",
            LOCAL,
            "Bí mật kinh doanh: giá vốn nồi chiên là 412.000 đ.",
        ));
        let log = g.audit_jsonl();
        for word in ["báo cáo", "Bí mật", "412.000", "nồi chiên", "nv001"] {
            assert!(!log.contains(word), "{word} in the log");
        }
    }
}
