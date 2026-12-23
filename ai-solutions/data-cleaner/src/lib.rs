//! Cleaning a messy customer spreadsheet with a closed set of actions (AI solution 40).
//!
//! The model looks at the headers and a few sample values and chooses, for each column, one action
//! from a fixed list (clean a name, a Vietnamese phone number, a date written day first, a province,
//! an amount…). It cannot write code or edit cells. Code then tests each chosen action on the whole
//! column and refuses one that fails on most values, applies the rest, flags the cells it cannot
//! read instead of guessing, and removes duplicate customers by phone number. Every change is counted
//! in a report.

use czai::date::Date;
use czai::llm::{Error, Llm, Request, json_from};
use czai::ml::Rng;
use czai::text::{fold, parse_number};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Name,
    PhoneVn,
    Email,
    DateDayFirst,
    DateYearFirst,
    Province,
    AmountVnd,
    Text,
    None,
}

pub const ACTIONS: [Action; 9] = [
    Action::Name,
    Action::PhoneVn,
    Action::Email,
    Action::DateDayFirst,
    Action::DateYearFirst,
    Action::Province,
    Action::AmountVnd,
    Action::Text,
    Action::None,
];

impl Action {
    pub fn id(self) -> &'static str {
        match self {
            Action::Name => "person_name",
            Action::PhoneVn => "phone_vn",
            Action::Email => "email",
            Action::DateDayFirst => "date_day_first",
            Action::DateYearFirst => "date_year_first",
            Action::Province => "province_vn",
            Action::AmountVnd => "amount_vnd",
            Action::Text => "trim_text",
            Action::None => "leave_as_is",
        }
    }

    pub fn from_id(id: &str) -> Option<Action> {
        ACTIONS.iter().copied().find(|a| a.id() == id)
    }

    pub fn describe(self) -> &'static str {
        match self {
            Action::Name => "trim, single spaces, capitalise each word (Vietnamese names)",
            Action::PhoneVn => "Vietnamese mobile number to 0xxxxxxxxx (handles +84, spaces, dots)",
            Action::Email => "trim and lower-case an email address",
            Action::DateDayFirst => "date written day first (25/12/1990, 25-12-90) to YYYY-MM-DD",
            Action::DateYearFirst => "date written year first (1990/12/25) to YYYY-MM-DD",
            Action::Province => {
                "province or city name to its standard form (HCM, Sài Gòn → TP. Hồ Chí Minh)"
            }
            Action::AmountVnd => "amount in đồng (12.500.000, 12,5tr, 500k) to a whole number",
            Action::Text => "trim and single spaces only",
            Action::None => "leave the column unchanged",
        }
    }

    /// Clean one value. `None` means the value cannot be read with this action.
    pub fn apply(self, raw: &str) -> Option<String> {
        let value = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        if value.is_empty() {
            return Some(String::new());
        }
        match self {
            Action::Name => name(&value),
            Action::PhoneVn => phone(&value),
            Action::Email => email(&value),
            Action::DateDayFirst => date(&value, false),
            Action::DateYearFirst => date(&value, true),
            Action::Province => province(&value).map(String::from),
            Action::AmountVnd => amount(&value).map(|a| a.to_string()),
            Action::Text => Some(value),
            Action::None => Some(raw.to_string()),
        }
    }
}

fn name(value: &str) -> Option<String> {
    if value.chars().any(|c| c.is_ascii_digit() || c == '@') {
        return None;
    }
    Some(
        value
            .split(' ')
            .map(|w| {
                let lower = w.to_lowercase();
                let mut chars = lower.chars();
                chars.next().map_or(String::new(), |first| {
                    first.to_uppercase().collect::<String>() + chars.as_str()
                })
            })
            .collect::<Vec<_>>()
            .join(" "),
    )
}

fn phone(value: &str) -> Option<String> {
    if value.chars().any(char::is_alphabetic) {
        return None;
    }
    let digits: String = value.chars().filter(char::is_ascii_digit).collect();
    let local = if digits.len() == 11 && digits.starts_with("84") {
        format!("0{}", &digits[2..])
    } else if digits.len() == 9 && digits.starts_with(['3', '5', '7', '8', '9']) {
        format!("0{digits}")
    } else {
        digits
    };
    let valid = local.len() == 10
        && local.starts_with('0')
        && local[1..].starts_with(['3', '5', '7', '8', '9']);
    valid.then_some(local)
}

fn email(value: &str) -> Option<String> {
    let lower = value.to_lowercase().replace(' ', "");
    let ok = Regex::new(r"^[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}$").expect("regex");
    ok.is_match(&lower).then_some(lower)
}

fn date(value: &str, year_first: bool) -> Option<String> {
    let parts: Vec<&str> = value
        .split(['/', '-', '.', ' '])
        .filter(|p| !p.is_empty())
        .collect();
    let numbers: Vec<u32> = parts
        .iter()
        .map(|p| p.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    let [a, b, c] = numbers[..] else { return None };
    let (y, m, d) = if parts[0].len() == 4 {
        // Year first is unambiguous whichever action was chosen.
        (a, b, c)
    } else if year_first {
        return None;
    } else {
        let year = if parts[2].len() == 2 {
            if c > 26 { 1900 + c } else { 2000 + c }
        } else {
            c
        };
        (year, b, a)
    };
    Date::new(y as i32, m, d).map(|d| d.to_string())
}

const PROVINCES: [(&str, &[&str]); 10] = [
    (
        "Hà Nội",
        &["ha noi", "hn", "tp ha noi", "thu do ha noi", "hanoi"],
    ),
    (
        "TP. Hồ Chí Minh",
        &[
            "ho chi minh",
            "tp ho chi minh",
            "tp hcm",
            "tphcm",
            "hcm",
            "sai gon",
            "saigon",
            "tp. hcm",
            "hcmc",
        ],
    ),
    ("Đà Nẵng", &["da nang", "dn", "tp da nang", "danang"]),
    ("Hải Phòng", &["hai phong", "hp", "tp hai phong"]),
    ("Cần Thơ", &["can tho", "tp can tho"]),
    ("Bình Dương", &["binh duong", "bd"]),
    ("Đồng Nai", &["dong nai", "bien hoa"]),
    ("Khánh Hòa", &["khanh hoa", "nha trang"]),
    ("Quảng Ninh", &["quang ninh", "ha long"]),
    ("Nghệ An", &["nghe an", "vinh"]),
];

fn province(value: &str) -> Option<&'static str> {
    let key = fold(value)
        .replace(['.', ','], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let key = key.strip_prefix("tinh ").unwrap_or(&key).to_string();
    PROVINCES
        .iter()
        .find(|(canonical, variants)| {
            fold(canonical).replace('.', "") == key || variants.contains(&key.as_str())
        })
        .map(|(canonical, _)| *canonical)
}

fn amount(value: &str) -> Option<i64> {
    let lower = fold(value).replace(' ', "");
    let pattern = Regex::new(r"^(\d[\d.,]*)(trieu|tr|nghin|ngan|k|d|vnd|dong)?$").expect("regex");
    let c = pattern.captures(&lower)?;
    let n = parse_number(&c[1])?;
    let scale = match c.get(2).map(|m| m.as_str()) {
        Some("trieu" | "tr") => 1e6,
        Some("nghin" | "ngan" | "k") => 1e3,
        _ => 1.0,
    };
    Some((n * scale).round() as i64)
}

// ---------------------------------------------------------------------------------------------
// The table and the plan.

#[derive(Clone, Debug)]
pub struct Table {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn column(&self, c: usize) -> impl Iterator<Item = &str> {
        self.rows.iter().map(move |r| r[c].as_str())
    }

    /// Up to `n` distinct non-empty values from a column, in order of appearance.
    pub fn samples(&self, c: usize, n: usize) -> Vec<&str> {
        let mut seen = HashSet::new();
        self.column(c)
            .filter(|v| !v.trim().is_empty() && seen.insert(*v))
            .take(n)
            .collect()
    }
}

pub fn plan_schema(table: &Table) -> Value {
    let ids: Vec<&str> = ACTIONS.iter().map(|a| a.id()).collect();
    let mut properties = serde_json::Map::new();
    for h in &table.headers {
        properties.insert(h.clone(), json!({"enum": ids}));
    }
    json!({"type": "object", "properties": properties, "required": table.headers, "additionalProperties": false})
}

pub fn plan_prompt(table: &Table) -> String {
    let actions: Vec<String> = ACTIONS
        .iter()
        .map(|a| format!("- {}: {}", a.id(), a.describe()))
        .collect();
    let columns: Vec<String> = (0..table.headers.len())
        .map(|c| {
            format!(
                "- \"{}\": {}",
                table.headers[c],
                table
                    .samples(c, 6)
                    .iter()
                    .map(|s| format!("\"{s}\""))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect();
    format!(
        "Choose one clean-up action for each column of a customer spreadsheet. Pick from:\n{}\n\nColumns with sample values:\n{}",
        actions.join("\n"),
        columns.join("\n")
    )
}

pub const SYSTEM: &str = "You plan data clean-up. For each column, choose the one action from the list that fits \
its values. Choose leave_as_is if none fits. You only choose; code applies the actions and checks them.";

/// Ask the model for one action per column.
pub fn plan(llm: &dyn Llm, table: &Table) -> Result<Vec<Action>, Error> {
    let schema = plan_schema(table);
    let request = Request::new(SYSTEM)
        .user(plan_prompt(table))
        .schema(schema.clone());
    let answer = json_from(llm, &request, &schema)?;
    Ok(table
        .headers
        .iter()
        .map(|h| {
            answer[h]
                .as_str()
                .and_then(Action::from_id)
                .unwrap_or(Action::None)
        })
        .collect())
}

/// An action is refused for a column if it cannot read more than this share of its non-empty values.
pub const MAX_FAILURES: f64 = 0.3;

#[derive(Clone, Debug, PartialEq)]
pub struct ColumnReport {
    pub header: String,
    pub chosen: Action,
    /// The action was refused because it failed on too many values.
    pub refused: bool,
    pub changed: usize,
    /// (row number in the input, value) that the action could not read: left as is and flagged.
    pub flagged: Vec<(usize, String)>,
}

#[derive(Clone, Debug)]
pub struct Cleaned {
    pub table: Table,
    /// Input row number for each output row.
    pub source_rows: Vec<usize>,
    pub columns: Vec<ColumnReport>,
    pub empty_rows: usize,
    /// (kept row, removed row), input row numbers.
    pub duplicates: Vec<(usize, usize)>,
}

/// Share of a column's non-empty values the action cannot read.
pub fn failure_rate(table: &Table, c: usize, action: Action) -> f64 {
    let values: Vec<&str> = table.column(c).filter(|v| !v.trim().is_empty()).collect();
    if values.is_empty() {
        return 0.0;
    }
    values.iter().filter(|v| action.apply(v).is_none()).count() as f64 / values.len() as f64
}

/// Apply a plan: refuse unsuitable actions, clean, flag, drop empty rows and duplicate phones.
pub fn apply(table: &Table, plan: &[Action]) -> Cleaned {
    let mut rows = table.rows.clone();
    let mut columns = Vec::new();
    for (c, action) in plan.iter().copied().enumerate() {
        let refused = action != Action::None && failure_rate(table, c, action) > MAX_FAILURES;
        let mut report = ColumnReport {
            header: table.headers[c].clone(),
            chosen: action,
            refused,
            changed: 0,
            flagged: Vec::new(),
        };
        if !refused {
            for (r, row) in rows.iter_mut().enumerate() {
                match action.apply(&row[c]) {
                    Some(clean) => {
                        if clean != row[c] {
                            report.changed += 1;
                            row[c] = clean;
                        }
                    }
                    None => report.flagged.push((r + 1, row[c].clone())),
                }
            }
        }
        columns.push(report);
    }
    let phone_column = plan
        .iter()
        .enumerate()
        .position(|(c, a)| *a == Action::PhoneVn && !columns[c].refused);
    let mut out = Vec::new();
    let mut source_rows = Vec::new();
    let mut empty_rows = 0;
    let mut duplicates = Vec::new();
    let mut seen: Vec<(String, usize)> = Vec::new();
    for (r, row) in rows.into_iter().enumerate() {
        if row.iter().all(|v| v.trim().is_empty()) {
            empty_rows += 1;
            continue;
        }
        let key = match phone_column {
            Some(p) if !row[p].is_empty() && phone(&row[p]).is_some() => row[p].clone(),
            _ => row.join("\u{1f}"),
        };
        if let Some((_, first)) = seen.iter().find(|(k, _)| *k == key) {
            duplicates.push((*first, r + 1));
            continue;
        }
        seen.push((key, r + 1));
        out.push(row);
        source_rows.push(r + 1);
    }
    Cleaned {
        table: Table {
            headers: table.headers.clone(),
            rows: out,
        },
        source_rows,
        columns,
        empty_rows,
        duplicates,
    }
}

// ---------------------------------------------------------------------------------------------
// Synthetic messy spreadsheets with known clean values.

pub struct Dataset {
    pub table: Table,
    /// The action a careful person would choose for each column.
    pub expected: Vec<Action>,
    /// The clean value of every cell, per input row; `None` for a value that cannot be cleaned.
    pub truth: Vec<Vec<Option<String>>>,
    /// Input rows (1-based) that repeat an earlier customer.
    pub duplicate_rows: Vec<usize>,
}

const FAMILY: [&str; 10] = [
    "Nguyễn", "Trần", "Lê", "Phạm", "Hoàng", "Huỳnh", "Phan", "Vũ", "Võ", "Đặng",
];
const MIDDLE: [&str; 8] = ["Văn", "Thị", "Minh", "Ngọc", "Thanh", "Hữu", "Thu", "Quốc"];
const GIVEN: [&str; 12] = [
    "An", "Bình", "Châu", "Dũng", "Giang", "Hà", "Khánh", "Linh", "Nam", "Phúc", "Quân", "Trang",
];

#[derive(Clone, Copy)]
enum Field {
    Name,
    Phone,
    Email,
    Birth,
    Province,
    Amount,
    Note,
}

const HEADERS: [(Field, &[&str]); 7] = [
    (
        Field::Name,
        &["Họ tên", "Họ và tên", "Tên khách hàng", "Full name"],
    ),
    (
        Field::Phone,
        &["SĐT", "Số điện thoại", "Điện thoại", "Mobile"],
    ),
    (Field::Email, &["Email", "E-mail", "Thư điện tử"]),
    (Field::Birth, &["Ngày sinh", "Ngày SN", "DOB", "Birthday"]),
    (
        Field::Province,
        &["Tỉnh/TP", "Tỉnh thành", "Thành phố", "City"],
    ),
    (
        Field::Amount,
        &["Doanh số 2026", "Doanh thu", "Tổng chi tiêu", "Revenue"],
    ),
    (Field::Note, &["Ghi chú", "Notes", "Nhận xét"]),
];

fn expected_action(field: Field) -> Action {
    match field {
        Field::Name => Action::Name,
        Field::Phone => Action::PhoneVn,
        Field::Email => Action::Email,
        Field::Birth => Action::DateDayFirst,
        Field::Province => Action::Province,
        Field::Amount => Action::AmountVnd,
        Field::Note => Action::Text,
    }
}

fn ascii_name(s: &str) -> String {
    fold(s).replace(' ', "")
}

/// A spreadsheet of `n` customers with mixed formats, typos, empty rows and repeats.
pub fn dataset(n: usize, seed: u64) -> Dataset {
    let mut rng = Rng::new(seed);
    let mut fields: Vec<Field> = HEADERS.iter().map(|(f, _)| *f).collect();
    rng.shuffle(&mut fields);
    let headers: Vec<String> = fields
        .iter()
        .map(|f| {
            rng.pick(
                HEADERS
                    .iter()
                    .find(|(g, _)| std::mem::discriminant(g) == std::mem::discriminant(f))
                    .expect("field")
                    .1,
            )
            .to_string()
        })
        .collect();
    let notes = [
        "",
        "",
        "",
        "khách quen",
        "  giao giờ hành chính ",
        "hay đổi   địa chỉ",
        "VIP",
    ];
    let mut rows = Vec::new();
    let mut truth = Vec::new();
    let mut duplicate_rows = Vec::new();
    let mut customers: Vec<(Vec<String>, Vec<Option<String>>)> = Vec::new();
    while rows.len() < n {
        if rng.chance(0.02) {
            rows.push(vec![String::new(); fields.len()]);
            truth.push(vec![Some(String::new()); fields.len()]);
            continue;
        }
        if !customers.is_empty() && rng.chance(0.05) {
            // The same customer again, typed differently. (Customers whose phone cannot be read
            // are not repeated: without a phone there is no reliable key.)
            let i = rng.range(0, customers.len() as i64) as usize;
            let (_, clean) = customers[i].clone();
            if clean.iter().any(Option::is_none) {
                continue;
            }
            let messy = fields
                .iter()
                .zip(&clean)
                .map(|(f, v)| mess(*f, v.as_deref().unwrap_or(""), &mut rng))
                .collect();
            rows.push(messy);
            truth.push(clean);
            duplicate_rows.push(rows.len());
            continue;
        }
        let full = format!(
            "{} {} {}",
            rng.pick(&FAMILY),
            rng.pick(&MIDDLE),
            rng.pick(&GIVEN)
        );
        let phone = format!(
            "0{}{:08}",
            rng.pick(&["3", "5", "7", "8", "9"]),
            rng.range(0, 99_999_999)
        );
        let email = format!("{}{}@mau.vn", ascii_name(&full), rng.range(1, 99));
        let birth = Date::new(
            rng.range(1960, 2005) as i32,
            rng.range(1, 13) as u32,
            rng.range(1, 29) as u32,
        )
        .expect("date");
        let place = rng.pick(&PROVINCES).0;
        let spent = rng.range(4, 600) * 50_000;
        let note = rng.pick(&notes).to_string();
        let mut clean: Vec<Option<String>> = fields
            .iter()
            .map(|f| {
                Some(match f {
                    Field::Name => full.clone(),
                    Field::Phone => phone.clone(),
                    Field::Email => email.clone(),
                    Field::Birth => birth.to_string(),
                    Field::Province => place.to_string(),
                    Field::Amount => spent.to_string(),
                    Field::Note => note.split_whitespace().collect::<Vec<_>>().join(" "),
                })
            })
            .collect();
        let mut messy: Vec<String> = fields
            .iter()
            .zip(&clean)
            .map(|(f, v)| mess(*f, v.as_deref().unwrap_or(""), &mut rng))
            .collect();
        // A few values nobody can clean: a phone number missing digits.
        if rng.chance(0.03) {
            let p = fields
                .iter()
                .position(|f| matches!(f, Field::Phone))
                .expect("phone");
            messy[p] = phone[..8].to_string();
            clean[p] = None;
        }
        // Formats no action knows. They must be flagged, not guessed.
        for (c, f) in fields.iter().enumerate() {
            let odd: &[&str] = match f {
                Field::Province => &["Thủ Đức", "Q. Bình Thạnh", "nước ngoài"],
                Field::Amount => &["khoảng 5 triệu", "5-6tr", "chưa rõ"],
                Field::Birth => &["Jan 5 1990", "1985", "15/13/1990"],
                _ => &[],
            };
            if !odd.is_empty() && rng.chance(0.01) {
                messy[c] = rng.pick(odd).to_string();
                clean[c] = None;
            }
        }
        customers.push((messy.clone(), clean.clone()));
        rows.push(messy);
        truth.push(clean);
    }
    Dataset {
        table: Table { headers, rows },
        expected: fields.iter().map(|f| expected_action(*f)).collect(),
        truth,
        duplicate_rows,
    }
}

/// Write a clean value the way people type it.
fn mess(field: Field, clean: &str, rng: &mut Rng) -> String {
    match field {
        Field::Name => match rng.range(0, 4) {
            0 => clean.to_uppercase(),
            1 => clean.to_lowercase(),
            2 => format!("  {}", clean.replace(' ', "  ")),
            _ => clean.to_string(),
        },
        Field::Phone => match rng.range(0, 5) {
            0 => format!("+84 {} {} {}", &clean[1..4], &clean[4..7], &clean[7..]),
            1 => format!("{}.{}.{}", &clean[..4], &clean[4..7], &clean[7..]),
            2 => clean[1..].to_string(),
            3 => format!("84{}", &clean[1..]),
            _ => clean.to_string(),
        },
        Field::Email => match rng.range(0, 3) {
            0 => clean.to_uppercase(),
            1 => format!(" {clean} "),
            _ => clean.to_string(),
        },
        Field::Birth => {
            let d = Date::parse(clean).expect("date");
            match rng.range(0, 4) {
                0 => format!("{}/{}/{}", d.day, d.month, d.year),
                1 => format!("{:02}-{:02}-{:02}", d.day, d.month, d.year % 100),
                2 => format!("{:02}.{:02}.{}", d.day, d.month, d.year),
                _ => clean.to_string(),
            }
        }
        Field::Province => {
            let variants = PROVINCES
                .iter()
                .find(|(c, _)| *c == clean)
                .expect("province")
                .1;
            match rng.range(0, 3) {
                0 => clean.to_string(),
                1 => rng.pick(variants).to_string(),
                _ => rng.pick(variants).to_uppercase(),
            }
        }
        Field::Amount => {
            let v: i64 = clean.parse().expect("amount");
            match rng.range(0, 5) {
                0 => czai::text::group_thousands(v),
                1 if v % 100_000 == 0 => {
                    format!("{}tr", (v as f64 / 1e6).to_string().replace('.', ","))
                }
                2 if v % 1000 == 0 && v < 1_000_000 => format!("{}k", v / 1000),
                3 => format!("{}đ", czai::text::group_thousands(v)),
                _ => clean.to_string(),
            }
        }
        Field::Note if rng.chance(0.5) => format!("  {}  ", clean.replace(' ', "   ")),
        Field::Note => clean.to_string(),
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Score {
    pub cells: usize,
    pub right: usize,
    /// Cells that cannot be cleaned, left as typed and flagged.
    pub unreadable_flagged: usize,
    pub unreadable: usize,
    pub duplicates_found: usize,
    pub duplicates: usize,
    /// Rows removed as duplicates that were not.
    pub wrongly_removed: usize,
}

/// Compare the cleaned table with the known clean values.
pub fn score(data: &Dataset, cleaned: &Cleaned) -> Score {
    let mut s = Score {
        duplicates: data.duplicate_rows.len(),
        ..Score::default()
    };
    let removed: HashSet<usize> = cleaned.duplicates.iter().map(|(_, r)| *r).collect();
    s.duplicates_found = data
        .duplicate_rows
        .iter()
        .filter(|r| removed.contains(r))
        .count();
    s.wrongly_removed = removed
        .iter()
        .filter(|r| !data.duplicate_rows.contains(r))
        .count();
    for (out_row, source) in cleaned.table.rows.iter().zip(&cleaned.source_rows) {
        let truth = &data.truth[source - 1];
        for (c, value) in out_row.iter().enumerate() {
            match &truth[c] {
                Some(clean) => {
                    s.cells += 1;
                    s.right += usize::from(value == clean);
                }
                None => {
                    s.unreadable += 1;
                    s.unreadable_flagged +=
                        usize::from(cleaned.columns[c].flagged.iter().any(|(r, _)| r == source));
                }
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    #[test]
    fn each_action_reads_the_usual_vietnamese_formats() {
        assert_eq!(
            Action::Name.apply("  NGUYỄN  văn   an ").unwrap(),
            "Nguyễn Văn An"
        );
        for p in [
            "+84 912 345 678",
            "0912.345.678",
            "912345678",
            "84912345678",
            "0912345678",
        ] {
            assert_eq!(
                Action::PhoneVn.apply(p).as_deref(),
                Some("0912345678"),
                "{p}"
            );
        }
        assert_eq!(Action::PhoneVn.apply("0912345"), None);
        assert_eq!(
            Action::Email.apply(" AN.NGUYEN@MAU.VN ").as_deref(),
            Some("an.nguyen@mau.vn")
        );
        for d in ["5/3/1990", "05-03-90", "05.03.1990", "1990-03-05"] {
            assert_eq!(
                Action::DateDayFirst.apply(d).as_deref(),
                Some("1990-03-05"),
                "{d}"
            );
        }
        assert_eq!(
            Action::DateDayFirst.apply("31/02/1990"),
            None,
            "no 31 February"
        );
        for p in ["HCM", "sài gòn", "Tp. HCM", "TP. Hồ Chí Minh", "tphcm"] {
            assert_eq!(
                Action::Province.apply(p).as_deref(),
                Some("TP. Hồ Chí Minh"),
                "{p}"
            );
        }
        for (raw, v) in [
            ("12.500.000", "12500000"),
            ("12,5tr", "12500000"),
            ("500k", "500000"),
            ("1.250.000đ", "1250000"),
        ] {
            assert_eq!(Action::AmountVnd.apply(raw).as_deref(), Some(v), "{raw}");
        }
    }

    #[test]
    fn the_right_plan_cleans_everything_it_can_and_flags_the_rest() {
        for seed in [1, 2, 3] {
            let data = dataset(300, seed);
            let cleaned = apply(&data.table, &data.expected);
            let s = score(&data, &cleaned);
            assert_eq!(s.right, s.cells, "seed {seed}");
            assert_eq!(s.unreadable_flagged, s.unreadable);
            assert_eq!(s.duplicates_found, s.duplicates);
            assert_eq!(s.wrongly_removed, 0);
            assert!(cleaned.columns.iter().all(|c| !c.refused));
        }
    }

    #[test]
    fn an_action_that_fails_on_most_of_a_column_is_refused() {
        let data = dataset(200, 4);
        let mut wrong = data.expected.clone();
        let amount = wrong.iter().position(|a| *a == Action::AmountVnd).unwrap();
        wrong[amount] = Action::DateDayFirst;
        let cleaned = apply(&data.table, &wrong);
        assert!(cleaned.columns[amount].refused);
        assert_eq!(
            cleaned.columns[amount].changed, 0,
            "the column is left alone"
        );
    }

    #[test]
    fn the_model_only_chooses_from_the_list() {
        let data = dataset(50, 5);
        let mut answer = serde_json::Map::new();
        for (h, a) in data.table.headers.iter().zip(&data.expected) {
            answer.insert(h.clone(), json!(a.id()));
        }
        let llm = Scripted::new().json(Value::Object(answer));
        assert_eq!(plan(&llm, &data.table).unwrap(), data.expected);
        // An invented action fails the schema.
        let mut bad = serde_json::Map::new();
        for h in &data.table.headers {
            bad.insert(h.clone(), json!("run_python"));
        }
        let llm = Scripted::new()
            .json(Value::Object(bad.clone()))
            .json(Value::Object(bad));
        assert!(plan(&llm, &data.table).is_err());
    }
}
