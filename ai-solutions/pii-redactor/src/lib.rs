//! Masking Vietnamese personal data before text goes to a model (AI solution 42).
//!
//! Support tickets and emails are full of phone numbers, citizen ID numbers, bank accounts and
//! names. Before such text is sent to any model, each piece of personal data is replaced with a
//! token such as `[PHONE_1]`; the same value always gets the same token, so the model can still
//! reason about it ("[NAME_1] called twice"). The table of tokens stays on your side. When the
//! answer comes back, tokens are swapped back, and any token the model invented or mangled is
//! flagged instead of passed on.
//!
//! Recognisers are patterns plus checks: a 12-digit number is a citizen ID only if its first three
//! digits are a real province code and the fourth is a valid century-and-sex digit, so most order
//! numbers are left alone.

use czai::ml::Rng;
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Email,
    Phone,
    CitizenId,
    BankAccount,
    TaxCode,
    Plate,
    BirthDate,
    Address,
    Name,
}

impl Kind {
    pub fn tag(self) -> &'static str {
        match self {
            Kind::Email => "EMAIL",
            Kind::Phone => "PHONE",
            Kind::CitizenId => "ID",
            Kind::BankAccount => "BANK",
            Kind::TaxCode => "TAX",
            Kind::Plate => "PLATE",
            Kind::BirthDate => "DOB",
            Kind::Address => "ADDRESS",
            Kind::Name => "NAME",
        }
    }
}

/// Province codes that open a 12-digit citizen ID (Thông tư 07/2016/TT-BCA).
const PROVINCE_CODES: [u32; 63] = [
    1, 2, 4, 6, 8, 10, 11, 12, 14, 15, 17, 19, 20, 22, 24, 25, 26, 27, 30, 31, 33, 34, 35, 36, 37,
    38, 40, 42, 44, 45, 46, 48, 49, 51, 52, 54, 56, 58, 60, 62, 64, 66, 67, 68, 70, 72, 74, 75, 77,
    79, 80, 82, 83, 84, 86, 87, 89, 91, 92, 93, 94, 95, 96,
];

pub fn valid_citizen_id(digits: &str) -> bool {
    digits.len() == 12
        && digits.chars().all(|c| c.is_ascii_digit())
        && PROVINCE_CODES.contains(&digits[..3].parse().unwrap_or(0))
        && digits[3..4] < *"4" // 0–3: born in the 1900s or 2000s, male or female
}

fn digits_of(s: &str) -> String {
    s.chars().filter(char::is_ascii_digit).collect()
}

/// A personal-data span found in a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: Kind,
}

pub struct Recognisers {
    rules: Vec<(Kind, Regex, usize)>,
}

/// One capitalised word ("Hà", "Nguyễn"); names never span a line break.
const CAPITALISED: &str = r"\p{Lu}\p{Ll}+\b";

impl Default for Recognisers {
    fn default() -> Self {
        Self::new()
    }
}

impl Recognisers {
    pub fn new() -> Self {
        let name = format!(r"({CAPITALISED}(?:[ ]+{CAPITALISED}){{0,3}})");
        // (kind, pattern, capture group holding the personal data)
        let rules = [
            (
                Kind::Email,
                r"\b[\w.+-]+@[\w-]+(?:\.[\w-]+)+\b".to_string(),
                0,
            ),
            (
                Kind::Phone,
                r"(?:\+84|\b0)[ .]?[35789]\d(?:[ .]?\d){7}\b".to_string(),
                0,
            ),
            (Kind::CitizenId, r"\b\d{12}\b".to_string(), 0),
            (
                Kind::BankAccount,
                r"(?i)(?:stk|số tài khoản|tài khoản số|account)[:\s]*((?:\d[\s.-]?){8,16}\d)"
                    .to_string(),
                1,
            ),
            (
                Kind::TaxCode,
                r"(?i)(?:mst|mã số thuế)[:\s]*(\d{10}(?:-\d{3})?)\b".to_string(),
                1,
            ),
            (
                Kind::Plate,
                r"\b(\d{2}[A-Z]{1,2}-?\d{3}\.?\d{2})\b".to_string(),
                1,
            ),
            (
                Kind::BirthDate,
                r"(?i)(?:sinh ngày|ngày sinh|dob)[:\s]*(\d{1,2}[/.-]\d{1,2}[/.-]\d{4})".to_string(),
                1,
            ),
            (
                Kind::Address,
                r"(?i)(?:địa chỉ|đ/c|giao tới|giao đến)[:\s]+([^\n]+?)(?:$|\n|\.\s)".to_string(),
                1,
            ),
            (
                Kind::Name,
                format!(
                    r"(?:\b(?:[Hh]ọ tên|[Hh]ọ và tên|[Tt]ên khách hàng|[Nn]gười liên hệ|[Nn]gười nhận)[:\s]+){name}"
                ),
                1,
            ),
            (
                Kind::Name,
                format!(r"\b(?:mình là|tôi là|em là|tên là|tên tôi là|tên mình là)\s+{name}"),
                1,
            ),
            (
                Kind::Name,
                format!(r"\b(?:[Aa]nh|[Cc]hị|[Ôô]ng|[Bb]à|[Cc]ô|[Cc]hú|[Bb]ác)\s+{name}"),
                1,
            ),
        ];
        Recognisers {
            rules: rules
                .into_iter()
                .map(|(k, p, g)| (k, Regex::new(&p).expect("pattern"), g))
                .collect(),
        }
    }

    /// Personal-data spans, longest first where they overlap.
    pub fn find(&self, text: &str) -> Vec<Span> {
        let mut spans = Vec::new();
        for (kind, pattern, group) in &self.rules {
            for c in pattern.captures_iter(text) {
                let Some(m) = c.get(*group) else { continue };
                let value = m.as_str().trim_end_matches([',', ' ']);
                let ok = match kind {
                    Kind::Phone => {
                        let d = digits_of(value);
                        d.len() == 10 || (d.len() == 11 && d.starts_with("84"))
                    }
                    Kind::CitizenId => valid_citizen_id(value),
                    Kind::Name => {
                        !STOP_NAMES.contains(&value.split_whitespace().next().unwrap_or(""))
                    }
                    _ => true,
                };
                if ok {
                    spans.push(Span {
                        start: m.start(),
                        end: m.start() + value.len(),
                        kind: *kind,
                    });
                }
            }
        }
        spans.sort_by_key(|s| (s.start, std::cmp::Reverse(s.end)));
        let mut kept: Vec<Span> = Vec::new();
        for s in spans {
            if kept.last().is_none_or(|k| s.start >= k.end) {
                kept.push(s);
            }
        }
        kept
    }
}

/// Capitalised words after "anh", "chị"… that are not names.
const STOP_NAMES: [&str; 8] = ["Shop", "Em", "Anh", "Chị", "Mình", "Bên", "Cảm", "Xin"];

/// Text with personal data replaced, and the table to put it back.
#[derive(Clone, Debug, Default)]
pub struct Redacted {
    pub text: String,
    /// token → original value
    pub table: BTreeMap<String, String>,
}

pub fn redact(recognisers: &Recognisers, text: &str) -> Redacted {
    let mut out = String::new();
    let mut table: BTreeMap<String, String> = BTreeMap::new();
    let mut counters: BTreeMap<Kind, usize> = BTreeMap::new();
    let mut last = 0;
    for s in recognisers.find(text) {
        let value = &text[s.start..s.end];
        // The same value (ignoring spaces and dots in numbers) always gets the same token.
        let key = |v: &str| {
            if matches!(s.kind, Kind::Name | Kind::Address | Kind::Email) {
                v.to_string()
            } else {
                digits_of(v)
            }
        };
        let existing = table
            .iter()
            .find(|(t, v)| t.starts_with(&format!("[{}_", s.kind.tag())) && key(v) == key(value))
            .map(|(t, _)| t.clone());
        let token = existing.unwrap_or_else(|| {
            let n = counters.entry(s.kind).or_default();
            *n += 1;
            let token = format!("[{}_{}]", s.kind.tag(), n);
            table.insert(token.clone(), value.to_string());
            token
        });
        out.push_str(&text[last..s.start]);
        out.push_str(&token);
        last = s.end;
    }
    out.push_str(&text[last..]);
    Redacted { text: out, table }
}

/// Put the original values back into a model's answer. Returns the text and the tokens that were
/// not in the table (invented or mangled by the model), which are left in place for a person.
pub fn restore(answer: &str, table: &BTreeMap<String, String>) -> (String, Vec<String>) {
    static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\[?\b(EMAIL|PHONE|ID|BANK|TAX|PLATE|DOB|ADDRESS|NAME)[ _-]?\d+\b\]?")
            .expect("regex")
    });
    let mut unknown = Vec::new();
    let restored = TOKEN.replace_all(answer, |c: &regex::Captures| {
        let found = &c[0];
        match table.get(found) {
            Some(original) => original.clone(),
            None => {
                unknown.push(found.to_string());
                found.to_string()
            }
        }
    });
    (restored.into_owned(), unknown)
}

/// The rule many teams start with: hide emails and every run of nine or more digits.
pub fn naive_redact(text: &str) -> String {
    let email = Regex::new(r"\b[\w.+-]+@[\w-]+(?:\.[\w-]+)+\b").expect("regex");
    let digits = Regex::new(r"\d(?:[\s.]?\d){8,}").expect("regex");
    digits
        .replace_all(&email.replace_all(text, "[EMAIL]"), "[NUMBER]")
        .into_owned()
}

// ---------------------------------------------------------------------------------------------
// Synthetic support messages with known personal data and look-alike numbers.

pub struct Message {
    pub text: String,
    /// Personal data planted in the text, with its kind.
    pub personal: Vec<(Kind, String)>,
    /// Look-alikes that must stay: order numbers, amounts, dates, hotlines, product codes.
    pub keep: Vec<String>,
}

const FAMILY: [&str; 8] = ["Nguyễn", "Trần", "Lê", "Phạm", "Hoàng", "Vũ", "Đặng", "Bùi"];
const MIDDLE: [&str; 6] = ["Văn", "Thị", "Minh", "Thu", "Quốc", "Ngọc"];
const GIVEN: [&str; 10] = [
    "An", "Bình", "Hà", "Lan", "Minh", "Nam", "Phúc", "Quân", "Trang", "Tùng",
];
const STREETS: [&str; 5] = [
    "Nguyễn Trãi",
    "Lê Lợi",
    "Trần Hưng Đạo",
    "Hai Bà Trưng",
    "Lý Thường Kiệt",
];
const WARDS: [&str; 4] = [
    "phường Bến Thành",
    "phường Thanh Xuân",
    "phường Hải Châu",
    "phường Ninh Kiều",
];
const BANKS: [&str; 4] = ["Vietcombank", "Techcombank", "MB", "ACB"];

pub fn messages(n: usize, seed: u64) -> Vec<Message> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    for i in 0..n {
        let full = format!(
            "{} {} {}",
            rng.pick(&FAMILY),
            rng.pick(&MIDDLE),
            rng.pick(&GIVEN)
        );
        let given = full.split(' ').next_back().expect("name").to_string();
        let phone = format!("09{}000{:04}", rng.range(0, 10), rng.range(0, 10_000));
        let spaced_phone = format!("{} {} {}", &phone[..4], &phone[4..7], &phone[7..]);
        let province = PROVINCE_CODES[rng.range(0, 63) as usize];
        let id = format!(
            "{province:03}{}{:02}000{:03}",
            rng.range(0, 4),
            rng.range(60, 100),
            rng.range(0, 1000)
        );
        let bank = format!(
            "0000 {:04} {:04}",
            rng.range(0, 10_000),
            rng.range(0, 10_000)
        );
        let tax = format!("00000000{:02}", rng.range(1, 100));
        let plate = format!(
            "{}{}-{:03}.{:02}",
            rng.pick(&["29", "30", "51", "43"]),
            rng.pick(&["A", "G", "LD"]),
            rng.range(0, 1000),
            rng.range(0, 100)
        );
        let email = format!("kh{}@mau.vn", rng.range(100, 99_999));
        let address = format!(
            "số {} đường {}, {}",
            rng.range(1, 300),
            rng.pick(&STREETS),
            rng.pick(&WARDS)
        );
        let birth = format!(
            "{:02}/{:02}/{}",
            rng.range(1, 29),
            rng.range(1, 13),
            rng.range(1965, 2005)
        );
        let order = format!("DH{}", rng.range(10_000_000, 99_999_999));
        let long_order = format!("2026122{}{:04}", rng.range(0, 10), rng.range(0, 10_000));
        let amount = czai::text::group_thousands(rng.range(2, 400) * 50_000);
        let day = format!("{}/12/2026", rng.range(1, 29));
        let product = format!("SP09{:08}", rng.range(0, 100_000_000));
        let (text, personal, keep) = match i % 6 {
            0 => (
                format!(
                    "Chào shop, mình là {full}, SĐT {spaced_phone}. Đơn {order} giao ngày {day} bị thiếu 2 hộp. Hoàn tiền giúp mình vào STK {bank} ngân hàng {}.",
                    rng.pick(&BANKS)
                ),
                vec![
                    (Kind::Name, full.clone()),
                    (Kind::Phone, spaced_phone.clone()),
                    (Kind::BankAccount, bank.clone()),
                ],
                vec![order.clone(), day.clone()],
            ),
            1 => (
                format!(
                    "Họ tên: {full}\nCCCD: {id}\nĐịa chỉ: {address}\nEmail: {email}\nMã đơn {long_order}, tổng {amount} đ."
                ),
                vec![
                    (Kind::Name, full.clone()),
                    (Kind::CitizenId, id.clone()),
                    (Kind::Address, address.clone()),
                    (Kind::Email, email.clone()),
                ],
                vec![long_order.clone(), amount.clone()],
            ),
            2 => (
                format!(
                    "Anh {given} nhờ gọi lại số {phone} trước 17h hôm nay, mã khiếu nại KN-{}. Hotline 1900 1234 không liên lạc được.",
                    rng.range(1000, 9999)
                ),
                vec![(Kind::Name, given.clone()), (Kind::Phone, phone.clone())],
                vec!["1900 1234".to_string()],
            ),
            3 => (
                format!(
                    "Xuất hóa đơn cho hộ kinh doanh, MST {tax}, người nhận chị {full}, giao tới {address}. Tổng {amount} đ, mã sản phẩm {product}."
                ),
                vec![
                    (Kind::TaxCode, tax.clone()),
                    (Kind::Name, full.clone()),
                    (Kind::Address, address.clone()),
                ],
                vec![amount.clone(), product.clone()],
            ),
            4 => (
                format!(
                    "Tài xế báo xe {plate} giao trễ đơn {order} ngày {day}; khách là bà {full}, gọi {phone}."
                ),
                vec![
                    (Kind::Plate, plate.clone()),
                    (Kind::Name, full.clone()),
                    (Kind::Phone, phone.clone()),
                ],
                vec![order.clone(), day.clone()],
            ),
            _ => (
                format!(
                    "Em cảm ơn shop. Em tên là {full}, sinh ngày {birth}, cần đổi size cho đơn {long_order}. Số lượng 3, đơn giá {amount} đ."
                ),
                vec![(Kind::Name, full.clone()), (Kind::BirthDate, birth.clone())],
                vec![long_order.clone(), amount.clone()],
            ),
        };
        out.push(Message {
            text,
            personal,
            keep,
        });
    }
    out
}

/// Hand-written cases outside the generator's patterns: (text, personal data, look-alikes to keep).
pub const HARD: [(&str, &[&str], &[&str]); 8] = [
    ("Lan ơi, đơn của Hùng bị trả về rồi.", &["Lan", "Hùng"], &[]),
    (
        "CCCD của khách: 079 090 000 123.",
        &["079 090 000 123"],
        &[],
    ),
    (
        "Email khách là lan.nguyen at mau dot vn.",
        &["lan.nguyen at mau dot vn"],
        &[],
    ),
    ("Giao hàng về Bà Rịa trước Tết.", &[], &["Bà Rịa"]),
    (
        "Nhờ chị Hai bên kho gọi lại 0912.000.345 (Zalo).",
        &["Hai", "0912.000.345"],
        &[],
    ),
    (
        "Số điện thoại: không chín một hai, không không không, ba bốn năm.",
        &["không chín một hai, không không không, ba bốn năm"],
        &[],
    ),
    (
        "Người nhận: anh Tuấn, SĐT +84 912 000 678.",
        &["Tuấn", "+84 912 000 678"],
        &[],
    ),
    (
        "Ông Nguyễn Văn A ở số 12 ngõ 34 Nguyễn Trãi muốn đổi hàng.",
        &["Nguyễn Văn A", "số 12 ngõ 34 Nguyễn Trãi"],
        &[],
    ),
];

#[derive(Clone, Debug, Default)]
pub struct Tally {
    /// Per kind: (hidden, planted).
    pub by_kind: BTreeMap<Kind, (usize, usize)>,
    pub kept: usize,
    pub keep_total: usize,
}

/// `value` appears in `text` as whole words ("An" is not in "Anh").
pub fn contains_words(text: &str, value: &str) -> bool {
    text.match_indices(value).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + value.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

/// How many planted values disappeared from the redacted text, and how many look-alikes survived.
pub fn tally(messages: &[Message], redacted: &[String]) -> Tally {
    let mut t = Tally::default();
    for (m, r) in messages.iter().zip(redacted) {
        for (kind, value) in &m.personal {
            let e = t.by_kind.entry(*kind).or_default();
            e.1 += 1;
            e.0 += usize::from(!contains_words(r, value));
        }
        for value in &m.keep {
            t.keep_total += 1;
            t.kept += usize::from(contains_words(r, value));
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn citizen_ids_need_a_real_province_code_and_century_digit() {
        assert!(valid_citizen_id("079090000123"));
        assert!(
            !valid_citizen_id("202612240017"),
            "an order number starting 202"
        );
        assert!(!valid_citizen_id("079590000123"), "century digit 5");
        assert!(!valid_citizen_id("07909000012"));
    }

    #[test]
    fn redacts_and_restores_with_consistent_tokens() {
        let r = Recognisers::new();
        let text = "Chị Trần Thu Hà gọi 0912 000 345, rồi gọi lại 0912000345. Email ha@mau.vn.";
        let red = redact(&r, text);
        assert_eq!(
            red.text,
            "Chị [NAME_1] gọi [PHONE_1], rồi gọi lại [PHONE_1]. Email [EMAIL_1]."
        );
        let (back, unknown) = restore("Đã gọi [PHONE_1] cho [NAME_1].", &red.table);
        assert_eq!(back, "Đã gọi 0912 000 345 cho Trần Thu Hà.");
        assert!(unknown.is_empty());
    }

    #[test]
    fn invented_or_mangled_tokens_are_flagged() {
        let r = Recognisers::new();
        let red = redact(&r, "Anh Minh, SĐT 0900000123.");
        let (back, unknown) = restore("Gọi [PHONE_2] hoặc PHONE 1 cho [NAME_1].", &red.table);
        assert_eq!(unknown, vec!["[PHONE_2]", "PHONE 1"]);
        assert!(back.contains("Minh"));
    }

    #[test]
    fn look_alike_numbers_stay() {
        let r = Recognisers::new();
        let text = "Đơn 202612240017 tổng 1.250.000 đ, hotline 1900 1234, mã SP0912345678, ngày 24/12/2026.";
        assert_eq!(redact(&r, text).text, text);
    }

    #[test]
    fn generated_messages_are_redacted_without_touching_look_alikes() {
        let r = Recognisers::new();
        let msgs = messages(120, 1);
        let red: Vec<String> = msgs.iter().map(|m| redact(&r, &m.text).text).collect();
        let t = tally(&msgs, &red);
        for (kind, (hidden, planted)) in &t.by_kind {
            assert_eq!(hidden, planted, "{kind:?}");
        }
        assert_eq!(t.kept, t.keep_total);
    }
}
