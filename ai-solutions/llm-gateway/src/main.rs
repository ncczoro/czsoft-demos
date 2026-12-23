//! Sends a day's worth of requests from five teams through the gateway, then prints what each
//! got, what each team spent, the audit log, and a check that no prompt text reached the log.

use czai::cli::{self, Args};
use czai::llm::{Block, Claude, Error, Llm, Ollama, Request, Response, Stop};
use llm_gateway::{Backend, Call, Gateway, LOCAL, Reply, TEAMS};
use serde_json::json;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

const SYSTEM: &str = "Bạn là trợ lý nội bộ của một công ty phân phối. Trả lời ngắn gọn bằng tiếng Việt. \
Giữ nguyên các mã trong ngoặc vuông như [NAME_1] hay [PHONE_1]: hệ thống sẽ thay chúng bằng thông tin thật.";

/// (team, user, model asked for, prompt, max_tokens)
fn samples() -> Vec<(&'static str, &'static str, &'static str, String, u32)> {
    let ledger: String = (1..=2_500)
        .map(|i| {
            format!(
                "{i:04} | 2026-12-{:02} | TK 131 | KH-{:04} | {} đ\n",
                i % 28 + 1,
                i % 300,
                150_000 + i * 1_000
            )
        })
        .collect();
    vec![
        ("support", "nv014", LOCAL, "Soạn tin nhắn xin lỗi gửi chị Phạm Thu Mẫu (SĐT 0900 000 214) vì đơn DH-1042 giao trễ 2 ngày. Hẹn giao trước 17 giờ mai.".into(), 300),
        ("support", "nv022", LOCAL, "Soạn tin nhắn xin lỗi gửi chị Vũ Lan Mẫu (SĐT 0900 000 377) vì đơn DH-1042 giao trễ 2 ngày. Hẹn giao trước 17 giờ mai.".into(), 300),
        ("hr", "nv003", "claude-opus-5-5", "Tóm tắt trong 3 ý: anh Trần Văn Mẫu, sinh ngày 02/09/1995, hoàn thành thử việc; điểm mạnh là chăm sóc khách hàng, cần cải thiện báo cáo tuần.".into(), 300),
        ("sales", "nv031", "claude-opus-5-5", "Viết email chào giá 200 thùng nước suối 500 ml cho người liên hệ Lê Thị Mẫu, email mau.le@example.com. Giá 96.000 đ/thùng chưa VAT, giao trong 3 ngày.".into(), 600),
        ("marketing", "nv040", LOCAL, "Viết 3 khẩu hiệu cho chương trình Tết.".into(), 200),
        ("marketing", "nv040", "claude-opus-5-5", "Viết 20 bài đăng Facebook cho chương trình Tết, mỗi bài 150 chữ.".into(), 8_000),
        ("marketing", "nv040", "claude-opus-5-5", "Viết 3 khẩu hiệu cho chương trình Tết, mỗi câu dưới 10 chữ.".into(), 200),
        ("finance", "nv050", LOCAL, format!("Kiểm tra sổ cái sau và tìm các dòng sai lệch:\n{ledger}"), 1_000),
        ("thuc-tap", "tt001", LOCAL, "Giải thích cách tính thuế VAT 8%.".into(), 200),
        ("support", "nv014", "claude-opus-5-5", "Khách hỏi đơn giao tới 12 Đường Mẫu, Phường 1, Quận Mẫu. Trả lời: đơn đang trên xe, dự kiến giao chiều nay.".into(), 200),
        ("support", "nv014", "claude-haiku-5-5", "Tóm tắt khiếu nại: anh Đặng Minh Mẫu, STK 0001 2345 6789, bị trừ tiền hai lần cho đơn DH-1077.".into(), 200),
    ]
}

/// Personal values planted in the samples: none may appear in the log.
const PLANTED: [&str; 13] = [
    "Phạm Thu Mẫu",
    "0900 000 214",
    "Vũ Lan Mẫu",
    "0900 000 377",
    "Trần Văn Mẫu",
    "02/09/1995",
    "Lê Thị Mẫu",
    "mau.le@example.com",
    "12 Đường Mẫu",
    "Đặng Minh Mẫu",
    "0001 2345 6789",
    "nv014",
    "tt001",
];

/// Passes requests on and keeps a copy of what left the gateway, to show it.
struct Tap {
    inner: Box<dyn Llm>,
    seen: Rc<RefCell<Vec<String>>>,
}

impl Llm for Tap {
    fn complete(&self, request: &Request) -> Result<Response, Error> {
        self.seen
            .borrow_mut()
            .push(request.user_text().trim().to_string());
        self.inner.complete(request)
    }
    fn label(&self) -> String {
        self.inner.label()
    }
}

/// Answers at once, to time the gateway's own work.
struct Instant0;

impl Llm for Instant0 {
    fn complete(&self, _: &Request) -> Result<Response, Error> {
        Ok(Response {
            blocks: vec![Block::Text("Đã ghi nhận yêu cầu của [NAME_1].".into())],
            stop: Stop::EndTurn,
            raw_content: json!([]),
            model: "instant".into(),
        })
    }
    fn label(&self) -> String {
        "instant".into()
    }
}

fn short(text: &str, n: usize) -> String {
    let one_line = text.replace('\n', " ");
    let mut out: String = one_line.chars().take(n).collect();
    if one_line.chars().count() > n {
        out.push('…');
    }
    out
}

fn main() {
    let args = Args::parse();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let local = Ollama::from_env();
    let local_label = local.label();
    let mut backends = HashMap::new();
    backends.insert(
        LOCAL.to_string(),
        Backend::Live(Box::new(Tap {
            inner: Box::new(local),
            seen: seen.clone(),
        })),
    );
    for model in ["claude-opus-5-5", "claude-haiku-5-5"] {
        let backend = match Claude::from_env() {
            Some(c) => Backend::Live(Box::new(c.with_model(model))),
            None => Backend::DryRun,
        };
        backends.insert(model.to_string(), backend);
    }
    let live_claude = Claude::from_env().is_some();
    println!(
        "Local model: {local_label}. Claude: {}.\n",
        if live_claude {
            "live (server-side fallbacks on)"
        } else {
            "dry run (no ANTHROPIC_API_KEY or ANTHROPIC_AUTH_TOKEN)"
        }
    );

    let mut g = Gateway::new(backends, 2026);
    let samples = samples();
    let mut rows = Vec::new();
    let started = Instant::now();
    for (i, (team, user, model, prompt, max_tokens)) in samples.iter().enumerate() {
        let before = seen.borrow().len();
        let t = Instant::now();
        let reply = g.handle(&Call {
            team,
            user,
            model,
            system: SYSTEM,
            prompt,
            max_tokens: *max_tokens,
        });
        let secs = t.elapsed().as_secs_f64();
        let entry = &g.audit[i];
        println!(
            "#{} {team} asked for {model}: {}",
            i + 1,
            short(prompt, 110)
        );
        if let Some(sent) = seen.borrow().get(before) {
            println!("   sent to the model: {}", short(sent, 110));
        }
        match &reply {
            Reply::Answer { text, .. } => println!("   answer: {}\n", short(text, 160)),
            Reply::Refused(why) => println!("   refused: {why}\n"),
        }
        rows.push(vec![
            format!("{}", i + 1),
            team.to_string(),
            entry["model"].as_str().unwrap_or("-").to_string(),
            entry["decision"].as_str().unwrap_or("-").to_string()
                + if entry["dry_run"] == true {
                    " (dry run)"
                } else {
                    ""
                },
            entry["cost_vnd"]
                .as_f64()
                .map(|c| format!("{c:.2}"))
                .unwrap_or_else(|| "-".into()),
            format!("{secs:.1} s"),
        ]);
    }
    let total = started.elapsed().as_secs_f64();
    println!(
        "{}",
        cli::table(
            &["#", "Team", "Model used", "Decision", "Cost (đ)", "Time"],
            &rows
        )
    );

    let mut spend = Vec::new();
    for team in &TEAMS {
        spend.push(vec![
            team.name.to_string(),
            format!("{:.2}", g.spent.get(team.name).copied().unwrap_or(0.0)),
            format!("{:.0}", team.monthly_budget_vnd),
            team.models.join(", "),
        ]);
    }
    println!(
        "{}",
        cli::table(
            &["Team", "Spent (đ)", "Monthly budget (đ)", "May use"],
            &spend
        )
    );

    let log = g.audit_jsonl();
    println!("Audit log ({} lines):\n{log}\n", g.audit.len());

    // Leak check: personal values, and every three-word phrase of every prompt.
    let leaked_values = PLANTED.iter().filter(|v| log.contains(*v)).count();
    let phrases = |long: bool| {
        let mut total = 0;
        let mut leaked = 0;
        for (_, _, _, prompt, _) in samples.iter().filter(|s| (s.3.len() > 2_000) == long) {
            let words: Vec<&str> = prompt.split_whitespace().collect();
            for w in words.windows(3) {
                total += 1;
                leaked += usize::from(log.contains(&w.join(" ")));
            }
        }
        (leaked, total)
    };
    let (short_leaked, short_total) = phrases(false);
    let (ledger_leaked, ledger_total) = phrases(true);
    println!(
        "In the log: {leaked_values} of {} personal values; {short_leaked} of {short_total} three-word phrases from the short prompts; {ledger_leaked} of {ledger_total} from the pasted ledger.",
        PLANTED.len()
    );
    let unknown: u64 = g
        .audit
        .iter()
        .filter_map(|e| e["unknown_tokens_in_answer"].as_u64())
        .sum();
    println!(
        "Tokens the model invented or changed (left for a person): {unknown}. Whole run: {total:.1} s.\n"
    );

    // The gateway's own cost per request, with a model that answers at once.
    let n: usize = args
        .value("--overhead")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2_000);
    let mut fast = Gateway::new(
        HashMap::from([(LOCAL.to_string(), Backend::Live(Box::new(Instant0)))]),
        1,
    );
    let t = Instant::now();
    for i in 0..n {
        let prompt = format!(
            "Khách hàng anh Lý Văn Mẫu (SĐT 0900 {:03} {:03}) hỏi về đơn DH-{i}.",
            i % 1000,
            i / 1000
        );
        fast.handle(&Call {
            team: "support",
            user: "nv014",
            model: LOCAL,
            system: SYSTEM,
            prompt: &prompt,
            max_tokens: 200,
        });
    }
    let miss = t.elapsed().as_secs_f64() / n as f64;
    let t = Instant::now();
    for _ in 0..n {
        fast.handle(&Call {
            team: "support",
            user: "nv014",
            model: LOCAL,
            system: SYSTEM,
            prompt: "Khách hàng anh Lý Văn Mẫu (SĐT 0900 000 000) hỏi về đơn DH-0.",
            max_tokens: 200,
        });
    }
    let hit = t.elapsed().as_secs_f64() / n as f64;
    println!(
        "Gateway work per request ({n} requests, model time excluded): {:.0} µs on a cache miss, {:.0} µs on a hit.",
        miss * 1e6,
        hit * 1e6
    );
}
