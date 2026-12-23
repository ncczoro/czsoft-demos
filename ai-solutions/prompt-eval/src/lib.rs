//! Runs prompt versions against a fixed test set and gates a release on the results (AI solution 46).
//!
//! A prompt is code: a one-line change can fix three messages and break five others, and nobody
//! notices until customers do. Prompts live as text files (`data/prompts/v1.md`…). The harness runs
//! each version on the same labelled messages, scores it, lists every message that got worse, and
//! decides whether the candidate may replace the version in production.
//!
//! The task is the message routing of message-triage (AI solution 11): which team, and is it urgent.

use czai::llm::{Llm, Request, json_from};
use serde_json::{Value, json};
use std::time::Instant;

#[derive(Clone, Debug)]
pub struct Case {
    pub id: String,
    pub text: String,
    pub team: String,
    pub urgent: bool,
    /// Written before the prompts and never looked at while writing them.
    pub held_out: bool,
}

impl Case {
    /// Urgent messages must always be flagged: missing one is the costly mistake.
    pub fn must_pass(&self) -> bool {
        self.urgent
    }
}

/// 24 hand-written messages from message-triage (held out) and 16 written for this demo, which
/// were read while writing the prompts.
pub fn test_set() -> Vec<Case> {
    let mut cases: Vec<Case> = message_triage::handwritten()
        .into_iter()
        .enumerate()
        .map(|(i, h)| Case {
            id: format!("h{:02}", i + 1),
            text: h.text,
            team: h.team,
            urgent: h.urgent,
            held_out: true,
        })
        .collect();
    let extra: Value =
        serde_json::from_str(include_str!("../data/extra.json")).expect("extra.json");
    for (i, m) in extra.as_array().expect("array").iter().enumerate() {
        cases.push(Case {
            id: format!("d{:02}", i + 1),
            text: m["text"].as_str().unwrap_or_default().into(),
            team: m["team"].as_str().unwrap_or_default().into(),
            urgent: m["urgent"].as_bool().unwrap_or(false),
            held_out: false,
        });
    }
    cases
}

#[derive(Clone, Debug)]
pub struct Prompt {
    pub name: String,
    pub text: String,
    /// Fingerprint of the text, recorded with every result.
    pub hash: String,
}

impl Prompt {
    pub fn new(name: &str, text: &str) -> Self {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in text.bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        Prompt {
            name: name.into(),
            text: text.trim().into(),
            hash: format!("{:08x}", h >> 32),
        }
    }
}

pub fn prompts() -> Vec<Prompt> {
    vec![
        Prompt::new("v1", include_str!("../data/prompts/v1.md")),
        Prompt::new("v2", include_str!("../data/prompts/v2.md")),
        Prompt::new("v3", include_str!("../data/prompts/v3.md")),
    ]
}

pub fn schema() -> Value {
    let teams: Vec<&str> = message_triage::TEAMS.iter().map(|(id, _)| *id).collect();
    json!({
        "type": "object",
        "properties": {
            "team": {"type": "string", "enum": teams},
            "urgent": {"type": "boolean"},
            "reason": {"type": "string"}
        },
        "required": ["team", "urgent", "reason"],
        "additionalProperties": false
    })
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub id: String,
    pub team: Option<String>,
    pub urgent: Option<bool>,
    pub reason: String,
    /// The answer was JSON matching the schema.
    pub valid: bool,
    pub ms: u128,
}

impl Outcome {
    pub fn right(&self, case: &Case) -> bool {
        self.team.as_deref() == Some(case.team.as_str()) && self.urgent == Some(case.urgent)
    }
}

pub fn run(llm: &dyn Llm, prompt: &Prompt, cases: &[Case]) -> Vec<Outcome> {
    let schema = schema();
    cases
        .iter()
        .map(|case| {
            let request = Request::new(prompt.text.clone())
                .user(case.text.clone())
                .schema(schema.clone());
            let started = Instant::now();
            let answer = json_from(llm, &request, &schema);
            let ms = started.elapsed().as_millis();
            match answer {
                Ok(v) => Outcome {
                    id: case.id.clone(),
                    team: v["team"].as_str().map(str::to_string),
                    urgent: v["urgent"].as_bool(),
                    reason: v["reason"].as_str().unwrap_or_default().to_string(),
                    valid: true,
                    ms,
                },
                Err(e) => Outcome {
                    id: case.id.clone(),
                    team: None,
                    urgent: None,
                    reason: e.to_string(),
                    valid: false,
                    ms,
                },
            }
        })
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Score {
    pub total: usize,
    pub right: usize,
    pub team_right: usize,
    pub urgent_caught: usize,
    pub urgent_total: usize,
    pub false_urgent: usize,
    pub valid: usize,
    pub held_out_right: usize,
    pub held_out_total: usize,
    pub mean_ms: f64,
}

pub fn score(cases: &[Case], outcomes: &[Outcome]) -> Score {
    let mut s = Score::default();
    let mut ms = 0u128;
    for (case, o) in cases.iter().zip(outcomes) {
        s.total += 1;
        s.right += usize::from(o.right(case));
        s.team_right += usize::from(o.team.as_deref() == Some(case.team.as_str()));
        s.valid += usize::from(o.valid);
        if case.urgent {
            s.urgent_total += 1;
            s.urgent_caught += usize::from(o.urgent == Some(true));
        } else {
            s.false_urgent += usize::from(o.urgent == Some(true));
        }
        if case.held_out {
            s.held_out_total += 1;
            s.held_out_right += usize::from(o.right(case));
        }
        ms += o.ms;
    }
    s.mean_ms = if s.total == 0 {
        0.0
    } else {
        ms as f64 / s.total as f64
    };
    s
}

/// Exact McNemar test on the messages where the two versions disagree: `worse` is right before and
/// wrong now, `better` the reverse. Returns the two-sided p-value.
pub fn mcnemar(worse: usize, better: usize) -> f64 {
    let n = worse + better;
    if n == 0 {
        return 1.0;
    }
    let k = worse.min(better);
    // P(X <= k) for X ~ Binomial(n, 1/2), doubled.
    let mut term = 0.5f64.powi(n as i32); // C(n, 0) / 2^n
    let mut tail = term;
    for i in 1..=k {
        term *= (n - i + 1) as f64 / i as f64;
        tail += term;
    }
    (2.0 * tail).min(1.0)
}

#[derive(Clone, Debug)]
pub struct Gate {
    pub pass: bool,
    pub reasons: Vec<String>,
    /// Messages right with the baseline and wrong with the candidate.
    pub regressions: Vec<String>,
    pub improvements: Vec<String>,
    pub p_value: f64,
}

/// May `candidate` replace `baseline`? It must answer every message in valid JSON, flag every
/// urgent message, and not get more messages wrong than it puts right. The McNemar p-value says
/// whether a gain is evidence or could be chance; it does not decide.
pub fn gate(cases: &[Case], baseline: &[Outcome], candidate: &[Outcome]) -> Gate {
    let mut reasons = Vec::new();
    let mut regressions = Vec::new();
    let mut improvements = Vec::new();
    for ((case, b), c) in cases.iter().zip(baseline).zip(candidate) {
        match (b.right(case), c.right(case)) {
            (true, false) => regressions.push(case.id.clone()),
            (false, true) => improvements.push(case.id.clone()),
            _ => {}
        }
    }
    let invalid = candidate.iter().filter(|o| !o.valid).count();
    if invalid > 0 {
        reasons.push(format!("{invalid} answers were not valid JSON"));
    }
    let missed: Vec<&str> = cases
        .iter()
        .zip(candidate)
        .filter(|(case, o)| case.must_pass() && o.urgent != Some(true))
        .map(|(case, _)| case.id.as_str())
        .collect();
    if !missed.is_empty() {
        reasons.push(format!(
            "urgent messages not flagged: {}",
            missed.join(", ")
        ));
    }
    let p_value = mcnemar(regressions.len(), improvements.len());
    if regressions.len() > improvements.len() {
        reasons.push(format!(
            "worse on {} messages, better on {}",
            regressions.len(),
            improvements.len()
        ));
    }
    Gate {
        pass: reasons.is_empty(),
        reasons,
        regressions,
        improvements,
        p_value,
    }
}

/// One line per message, for a report file that can be diffed between runs.
pub fn report(prompt: &Prompt, model: &str, cases: &[Case], outcomes: &[Outcome]) -> Value {
    json!({
        "prompt": prompt.name,
        "prompt_hash": prompt.hash,
        "model": model,
        "results": cases.iter().zip(outcomes).map(|(c, o)| json!({
            "id": c.id,
            "expected": {"team": c.team, "urgent": c.urgent},
            "got": {"team": o.team, "urgent": o.urgent},
            "right": o.right(c),
            "reason": o.reason,
        })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn answer(team: &str, urgent: bool) -> Value {
        json!({"team": team, "urgent": urgent, "reason": "test"})
    }

    fn cases() -> Vec<Case> {
        let mk = |id: &str, team: &str, urgent: bool| Case {
            id: id.into(),
            text: format!("message {id}"),
            team: team.into(),
            urgent,
            held_out: id.starts_with('h'),
        };
        vec![
            mk("h1", "delivery", false),
            mk("h2", "technical", true),
            mk("d1", "payment", false),
            mk("d2", "other", false),
        ]
    }

    #[test]
    fn the_test_set_and_prompts_load() {
        let set = test_set();
        assert_eq!(set.len(), 40);
        assert_eq!(set.iter().filter(|c| c.urgent).count(), 7);
        assert_eq!(set.iter().filter(|c| c.held_out).count(), 24);
        let p = prompts();
        assert_eq!(p.len(), 3);
        assert!(p[2].text.starts_with(&p[1].text), "v3 is v2 plus examples");
        assert_ne!(p[1].hash, p[2].hash);
    }

    #[test]
    fn scoring_counts_teams_urgency_and_invalid_answers() {
        let model = Scripted::new()
            .json(answer("delivery", false))
            .json(answer("returns", true))
            .text("I think this is about payment.")
            .json(answer("other", true));
        let p = Prompt::new("t", "classify");
        let out = run(&model, &p, &cases());
        let s = score(&cases(), &out);
        assert_eq!((s.right, s.team_right, s.valid), (1, 2, 3));
        assert_eq!((s.urgent_caught, s.urgent_total, s.false_urgent), (1, 1, 1));
        assert_eq!((s.held_out_right, s.held_out_total), (1, 2));
        let requests = model.requests();
        assert!(
            requests.iter().all(|r| r.schema.is_some()),
            "the schema goes with every request"
        );
    }

    #[test]
    fn mcnemar_matches_the_binomial_tail() {
        assert!((mcnemar(0, 6) - 0.03125).abs() < 1e-12);
        assert!((mcnemar(1, 1) - 1.0).abs() < 1e-12);
        assert!((mcnemar(2, 8) - 0.109375).abs() < 1e-9);
        assert_eq!(mcnemar(0, 0), 1.0);
    }

    #[test]
    fn the_gate_blocks_a_missed_urgent_message_even_when_accuracy_rises() {
        let c = cases();
        let p = Prompt::new("t", "classify");
        let base = run(
            &Scripted::new()
                .json(answer("returns", false))
                .json(answer("technical", true))
                .json(answer("delivery", false))
                .json(answer("delivery", false)),
            &p,
            &c,
        );
        let cand = run(
            &Scripted::new()
                .json(answer("delivery", false))
                .json(answer("technical", false))
                .json(answer("payment", false))
                .json(answer("other", false)),
            &p,
            &c,
        );
        let g = gate(&c, &base, &cand);
        assert!(!g.pass);
        assert!(g.reasons[0].contains("h2"), "{:?}", g.reasons);
        assert_eq!(g.regressions, vec!["h2"]);
        assert_eq!(g.improvements, vec!["h1", "d1", "d2"]);
        // Going back is worse on three messages and better on one. With four messages that is not
        // evidence either way (p > 0.5), but a release must not break more than it fixes.
        let back = gate(&c, &cand, &base);
        assert!(!back.pass && back.p_value > 0.5, "{:?}", back.reasons);
        assert_eq!(back.reasons, vec!["worse on 3 messages, better on 1"]);
    }

    #[test]
    fn the_gate_passes_a_candidate_that_keeps_everything() {
        let c = cases();
        let p = Prompt::new("t", "classify");
        let script = || {
            Scripted::new()
                .json(answer("delivery", false))
                .json(answer("technical", true))
                .json(answer("payment", false))
                .json(answer("other", false))
        };
        let g = gate(&c, &run(&script(), &p, &c), &run(&script(), &p, &c));
        assert!(g.pass, "{:?}", g.reasons);
        assert!(g.regressions.is_empty());
    }
}
