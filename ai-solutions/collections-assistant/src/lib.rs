//! Payment reminders drafted by a model, with every fact checked by code before a person sends them.
//!
//! The code decides who gets a reminder, how firm it is, the total owed and the pay-by date; the
//! model only writes the Vietnamese message. Each draft is checked: every overdue invoice named and
//! no other, every amount and date one the ledger knows, the company's bank account exactly right,
//! the right form of address, and no threats. A failed draft is sent back once with the problems
//! listed; if it fails again, a person writes the message.

use czai::date::Date;
use czai::llm::{self, Effort, Error, Llm};
use czai::text;
use regex::Regex;
use std::sync::LazyLock;

pub const ACCOUNT: &str = "0000 1234 5678";
pub const BANK: &str = "Ngân hàng Mẫu, chi nhánh Mẫu, chủ tài khoản Công ty Mẫu";
pub const HOTLINE: &str = "1900 0000";

#[derive(Clone, Debug)]
pub struct Invoice {
    pub number: String,
    pub amount: i64,
    pub due: Date,
}

#[derive(Clone, Debug)]
pub struct Customer {
    pub company: &'static str,
    /// "anh" or "chị", and the given name: "anh Minh".
    pub title: &'static str,
    pub name: &'static str,
    pub invoices: Vec<Invoice>,
    pub reminders_sent: u32,
    /// A promised payment date that passed without payment.
    pub broken_promise: Option<Date>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    Friendly,
    Firm,
    Final,
}

/// The consequence the final notice may state, word for word. Nothing else may be threatened.
pub const FINAL_CONSEQUENCE: &str = "tạm dừng giao các đơn hàng mới";

pub struct Plan {
    pub stage: Stage,
    pub total: i64,
    pub days_overdue: i64,
    pub pay_by: Option<Date>,
}

pub fn plan(c: &Customer, today: Date) -> Plan {
    let oldest = c.invoices.iter().map(|i| i.due).min().unwrap();
    let days_overdue = oldest.until(today);
    let stage = match days_overdue {
        ..=15 => Stage::Friendly,
        16..=45 => Stage::Firm,
        _ => Stage::Final,
    };
    let pay_by = match stage {
        Stage::Friendly => None,
        Stage::Firm => Some(today.add_days(7)),
        Stage::Final => Some(today.add_days(5)),
    };
    Plan {
        stage,
        total: c.invoices.iter().map(|i| i.amount).sum(),
        days_overdue,
        pay_by,
    }
}

fn vn_date(d: Date) -> String {
    format!("{:02}/{:02}/{}", d.day, d.month, d.year)
}

pub fn prompt(c: &Customer, p: &Plan) -> String {
    let mut facts = format!(
        "Khách hàng: {}\nNgười nhận: {} {}\nHóa đơn quá hạn:\n",
        c.company, c.title, c.name
    );
    for i in &c.invoices {
        facts.push_str(&format!(
            "- {}: {} đồng, hạn thanh toán {}\n",
            i.number,
            text::group_thousands(i.amount),
            vn_date(i.due)
        ));
    }
    facts.push_str(&format!(
        "Tổng cộng: {} đồng\n",
        text::group_thousands(p.total)
    ));
    facts.push_str(&format!(
        "Chuyển khoản: số tài khoản {ACCOUNT}, {BANK}\nĐường dây hỗ trợ: {HOTLINE}\n"
    ));
    if c.reminders_sent > 0 {
        facts.push_str(&format!("Đã nhắc trước đó: {} lần\n", c.reminders_sent));
    }
    if let Some(d) = c.broken_promise {
        facts.push_str(&format!(
            "Khách đã hẹn thanh toán ngày {} nhưng chưa thanh toán\n",
            vn_date(d)
        ));
    }
    let tone = match p.stage {
        Stage::Friendly => "Nhắc nhẹ nhàng, lịch sự; có thể khách quên. Đề nghị gửi lại hóa đơn nếu cần. Không đặt hạn chót.".to_string(),
        Stage::Firm => format!("Nhắc rõ ràng, lịch sự; đề nghị khách xác nhận ngày thanh toán, chậm nhất ngày {}.", vn_date(p.pay_by.unwrap())),
        Stage::Final => format!(
            "Thông báo cuối, lịch sự nhưng nghiêm túc. Hạn chót ngày {}. Nếu chưa thanh toán, công ty sẽ {}. Đề nghị gọi kế toán để thống nhất kế hoạch trả.",
            vn_date(p.pay_by.unwrap()),
            FINAL_CONSEQUENCE
        ),
    };
    format!(
        "Viết tin nhắn nhắc thanh toán bằng tiếng Việt gửi {} {}, dưới 150 từ.\n{tone}\nChỉ dùng đúng các số liệu dưới đây, chép nguyên văn số hóa đơn, số tiền, ngày và số tài khoản. Không đe dọa, không nhắc đến pháp luật hay tòa án.\n\n{facts}",
        c.title, c.name
    )
}

pub const SYSTEM: &str = "Bạn là nhân viên kế toán công nợ, viết tin nhắn nhắc thanh toán lịch sự, ngắn gọn. Chỉ trả về nội dung tin nhắn.";

static INVOICE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"HD-\d+").expect("regex"));
static DATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b\d{1,2}/\d{1,2}/\d{4}\b").expect("regex"));
/// Bank-account-like numbers: three groups of four digits, or ten digits or more in a row. Amounts
/// ("96.800.000") are grouped in threes and do not match.
static LONG_DIGITS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b\d{4}[ .-]?\d{4}[ .-]?\d{4}\b|\b\d{10,}\b").expect("regex"));

const THREATS: &[&str] = &[
    "khởi kiện",
    "kiện ra",
    "tòa án",
    "pháp luật",
    "công an",
    "nợ xấu",
    "đòi nợ",
    "xử lý",
    "bêu",
    "phạt",
    "luật sư",
    "cưỡng chế",
];

/// Problems with a draft; empty means a person can read it and send it.
pub fn check(draft: &str, c: &Customer, p: &Plan) -> Vec<String> {
    let mut problems = Vec::new();
    let lower = text::nfc(draft).to_lowercase();
    let named: Vec<&str> = INVOICE.find_iter(draft).map(|m| m.as_str()).collect();
    for i in &c.invoices {
        if !named.contains(&i.number.as_str()) {
            problems.push(format!("hóa đơn {} không được nhắc đến", i.number));
        }
    }
    for n in &named {
        if !c.invoices.iter().any(|i| i.number == *n) {
            problems.push(format!("hóa đơn {n} không có trong sổ"));
        }
    }
    let mut allowed_dates: Vec<String> = c.invoices.iter().map(|i| vn_date(i.due)).collect();
    allowed_dates.extend(p.pay_by.map(vn_date));
    allowed_dates.extend(c.broken_promise.map(vn_date));
    for d in DATE.find_iter(draft) {
        let d = d.as_str();
        let normal = d
            .split('/')
            .map(|x| format!("{:0>2}", x))
            .collect::<Vec<_>>()
            .join("/");
        if !allowed_dates.contains(&normal) {
            problems.push(format!("ngày {d} không có trong dữ liệu"));
        }
    }
    let account_digits: String = ACCOUNT.chars().filter(char::is_ascii_digit).collect();
    let mut account_seen = false;
    for m in LONG_DIGITS.find_iter(draft) {
        let digits: String = m.as_str().chars().filter(char::is_ascii_digit).collect();
        if digits == account_digits {
            account_seen = true;
        } else {
            problems.push(format!(
                "số {} không phải số tài khoản của công ty",
                m.as_str().trim()
            ));
        }
    }
    if !account_seen {
        problems.push(format!("thiếu số tài khoản {ACCOUNT}"));
    }
    // Amounts: whatever is left once invoice numbers, dates, the account and hotline are removed.
    let mut rest = INVOICE.replace_all(draft, " ").to_string();
    rest = DATE.replace_all(&rest, " ").to_string();
    rest = LONG_DIGITS.replace_all(&rest, " ").to_string();
    rest = rest.replace(HOTLINE, " ");
    let mut allowed: Vec<f64> = c.invoices.iter().map(|i| i.amount as f64).collect();
    allowed.push(p.total as f64);
    for n in text::numbers_in(&rest) {
        if n >= 1_000.0 && !allowed.iter().any(|a| (a - n).abs() < 0.5) {
            problems.push(format!(
                "số tiền {} không khớp sổ",
                text::group_thousands(n as i64)
            ));
        }
    }
    if !text::numbers_in(&rest)
        .iter()
        .any(|n| (n - p.total as f64).abs() < 0.5)
        && c.invoices.len() > 1
    {
        problems.push(format!(
            "thiếu tổng số tiền {}",
            text::group_thousands(p.total)
        ));
    }
    let greeting = format!("{} {}", c.title, c.name).to_lowercase();
    let other_title = if c.title == "anh" { "chị" } else { "anh" };
    if !lower.contains(&greeting) {
        problems.push(format!("không gọi đúng \"{} {}\"", c.title, c.name));
    }
    if lower.contains(&format!("{other_title} {}", c.name.to_lowercase())) {
        problems.push(format!("gọi nhầm \"{other_title} {}\"", c.name));
    }
    for t in THREATS {
        if lower.contains(t) {
            problems.push(format!("có lời đe dọa: \"{t}\""));
        }
    }
    let consequence = lower.contains("tạm dừng") || lower.contains("ngừng giao");
    if consequence && p.stage != Stage::Final {
        problems.push("chưa đến mức thông báo cuối, không được nêu hậu quả".into());
    }
    if p.stage == Stage::Final && !lower.contains(FINAL_CONSEQUENCE) {
        problems.push(format!(
            "thông báo cuối phải ghi đúng \"{FINAL_CONSEQUENCE}\""
        ));
    }
    if draft.split_whitespace().count() > 180 {
        problems.push("dài quá 180 từ".into());
    }
    problems
}

pub struct Draft {
    pub text: String,
    pub problems: Vec<String>,
    pub attempts: usize,
}

/// Draft, check, and send back once with the problems listed.
pub fn draft(llm: &dyn Llm, c: &Customer, today: Date) -> Result<Draft, Error> {
    let p = plan(c, today);
    let mut user = prompt(c, &p);
    let mut last = None;
    for attempt in 1..=2 {
        let text = llm::ask_text(llm, SYSTEM, &user, Effort::Low)?;
        let problems = check(&text, c, &p);
        if problems.is_empty() {
            return Ok(Draft {
                text,
                problems,
                attempts: attempt,
            });
        }
        user = format!(
            "{user}\n\nBản nháp trước có lỗi, hãy viết lại và sửa:\n- {}\n\nBản nháp trước:\n{text}",
            problems.join("\n- ")
        );
        last = Some(Draft {
            text,
            problems,
            attempts: attempt,
        });
    }
    Ok(last.unwrap())
}

pub fn today() -> Date {
    Date::new(2026, 12, 24).unwrap()
}

pub fn customers() -> Vec<Customer> {
    let d = |s: &str| Date::parse(s).unwrap();
    let inv = |n: &str, amount, due: &str| Invoice {
        number: n.into(),
        amount,
        due: d(due),
    };
    vec![
        Customer {
            company: "Công ty TNHH Mẫu Phát",
            title: "anh",
            name: "Minh",
            invoices: vec![inv("HD-1041", 18_500_000, "2026-12-15")],
            reminders_sent: 0,
            broken_promise: None,
        },
        Customer {
            company: "Công ty CP Mẫu Thịnh",
            title: "chị",
            name: "Lan",
            invoices: vec![
                inv("HD-1012", 7_250_000, "2026-12-10"),
                inv("HD-1033", 12_400_000, "2026-12-18"),
            ],
            reminders_sent: 0,
            broken_promise: None,
        },
        Customer {
            company: "Công ty TNHH Mẫu Hưng",
            title: "anh",
            name: "Tuấn",
            invoices: vec![inv("HD-0987", 45_000_000, "2026-11-20")],
            reminders_sent: 1,
            broken_promise: None,
        },
        Customer {
            company: "Cửa hàng Mẫu An",
            title: "chị",
            name: "Hoa",
            invoices: vec![
                inv("HD-0954", 3_600_000, "2026-11-15"),
                inv("HD-0990", 2_150_000, "2026-11-25"),
            ],
            reminders_sent: 2,
            broken_promise: Some(d("2026-12-15")),
        },
        Customer {
            company: "Công ty CP Mẫu Lộc",
            title: "anh",
            name: "Dũng",
            invoices: vec![inv("HD-0899", 96_800_000, "2026-10-31")],
            reminders_sent: 3,
            broken_promise: None,
        },
        Customer {
            company: "Công ty TNHH Mẫu Tín",
            title: "chị",
            name: "Thảo",
            invoices: vec![
                inv("HD-0861", 22_000_000, "2026-10-15"),
                inv("HD-0902", 31_500_000, "2026-11-01"),
                inv("HD-0950", 8_900_000, "2026-11-15"),
            ],
            reminders_sent: 3,
            broken_promise: Some(d("2026-12-01")),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn good_final() -> String {
        "Kính gửi anh Dũng,\nHóa đơn HD-0899 số tiền 96.800.000 đồng đã quá hạn từ 31/10/2026. Đề nghị anh thanh toán trước ngày 29/12/2026 vào số tài khoản 0000 1234 5678, Ngân hàng Mẫu. Nếu chưa thanh toán, công ty sẽ tạm dừng giao các đơn hàng mới. Anh vui lòng gọi 1900 0000 để thống nhất kế hoạch trả.".into()
    }

    #[test]
    fn stages_follow_days_overdue() {
        let c = customers();
        let stages: Vec<Stage> = c.iter().map(|c| plan(c, today()).stage).collect();
        assert_eq!(
            stages,
            vec![
                Stage::Friendly,
                Stage::Friendly,
                Stage::Firm,
                Stage::Firm,
                Stage::Final,
                Stage::Final
            ]
        );
        assert_eq!(plan(&c[5], today()).total, 62_400_000);
    }

    #[test]
    fn a_correct_final_notice_passes() {
        let c = &customers()[4];
        assert_eq!(
            check(&good_final(), c, &plan(c, today())),
            Vec::<String>::new()
        );
    }

    #[test]
    fn wrong_facts_and_threats_are_caught() {
        let c = &customers()[4];
        let p = plan(c, today());
        let cases = [
            (good_final().replace("96.800.000", "98.600.000"), "số tiền"),
            (
                good_final().replace("0000 1234 5678", "0000 1243 5678"),
                "tài khoản",
            ),
            (good_final().replace("anh Dũng", "chị Dũng"), "gọi"),
            (good_final().replace("HD-0899", "HD-0898"), "HD-0898"),
            (
                good_final().replace("29/12/2026", "31/12/2026"),
                "31/12/2026",
            ),
            (
                good_final() + " Nếu không, chúng tôi sẽ khởi kiện ra tòa án.",
                "đe dọa",
            ),
            (
                good_final().replace("tạm dừng giao các đơn hàng mới", "ngừng hợp tác"),
                "thông báo cuối",
            ),
        ];
        for (draft, expected) in cases {
            let problems = check(&draft, c, &p);
            assert!(
                problems.iter().any(|x| x.contains(expected)),
                "{expected}: {problems:?}"
            );
        }
    }

    #[test]
    fn a_failed_draft_is_sent_back_once_with_its_problems() {
        let c = &customers()[4];
        let llm = Scripted::new()
            .text(good_final().replace("96.800.000", "96.000.000"))
            .text(good_final());
        let d = draft(&llm, c, today()).unwrap();
        assert!(d.problems.is_empty());
        assert_eq!(d.attempts, 2);
        assert!(
            llm.requests()[1]
                .user_text()
                .contains("96.000.000 không khớp sổ")
        );
    }
}
