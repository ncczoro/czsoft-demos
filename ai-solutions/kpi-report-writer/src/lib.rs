//! A monthly KPI report where every number is checked (AI solution 39).
//!
//! Code computes the facts: totals, changes, shares, rates. The model writes the prose from that
//! list and is told not to calculate anything. Code then reads every number back out of the text,
//! matches it to a fact allowing for the rounding the writer used ("4,8 tỷ" for 4.823.500.000), and
//! checks that "tăng" and "giảm" agree with the sign of the change they describe. A report with a
//! number that matches no fact goes back once with the problems listed, then to a person.

use czai::llm::{Effort, Error, Llm, ask_text};
use czai::ml::Rng;
use czai::text::{fold, group_thousands, parse_number};
use regex::Regex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Đồng.
    Money,
    /// A percentage: a change, a share or a rate.
    Percent,
    /// A change in a rate, in percentage points.
    Points,
    Count,
}

#[derive(Clone, Debug)]
pub struct Fact {
    pub id: String,
    pub label: String,
    pub value: f64,
    pub kind: Kind,
    /// A change: "tăng" or "giảm" must agree with its sign.
    pub signed: bool,
}

/// "4,82 tỷ", "806,5 triệu".
pub fn money_words(v: f64) -> String {
    if v.abs() >= 1e9 {
        format!("{} tỷ", decimal(v / 1e9, 2))
    } else {
        format!("{} triệu", decimal(v / 1e6, 1))
    }
}

/// A number with a decimal comma: decimal(12.46, 1) = "12,5".
pub fn decimal(v: f64, places: usize) -> String {
    format!("{v:.places$}").replace('.', ",")
}

impl Fact {
    /// How the fact is shown to the model.
    pub fn shown(&self) -> String {
        let sign = |v: f64| if v > 0.0 && self.signed { "+" } else { "" };
        match self.kind {
            Kind::Money => format!(
                "{} đồng ({} đ)",
                money_words(self.value),
                group_thousands(self.value.round() as i64)
            ),
            Kind::Percent => format!("{}{}%", sign(self.value), decimal(self.value, 1)),
            Kind::Points => format!(
                "{}{} điểm phần trăm",
                sign(self.value),
                decimal(self.value, 1)
            ),
            Kind::Count => group_thousands(self.value.round() as i64),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Synthetic monthly data.

pub const REGIONS: [&str; 3] = ["Miền Bắc", "Miền Trung", "Miền Nam"];
pub const CHANNELS: [&str; 2] = ["Cửa hàng", "Online"];

#[derive(Clone, Debug)]
pub struct Month {
    pub name: String,
    /// Revenue by region and channel, in đồng.
    pub revenue: [[f64; 2]; 3],
    pub orders: f64,
    pub returns: f64,
    pub new_customers: f64,
    pub target: f64,
}

impl Month {
    pub fn total(&self) -> f64 {
        self.revenue.iter().flatten().sum()
    }
    pub fn region(&self, r: usize) -> f64 {
        self.revenue[r].iter().sum()
    }
    pub fn channel(&self, c: usize) -> f64 {
        self.revenue.iter().map(|r| r[c]).sum()
    }
}

/// Four months of a household-goods distributor, each a random step from the one before.
pub fn months(seed: u64) -> Vec<Month> {
    let mut rng = Rng::new(seed);
    let names = [
        "tháng 8/2026",
        "tháng 9/2026",
        "tháng 10/2026",
        "tháng 11/2026",
    ];
    let mut revenue = [[1.10e9, 0.52e9], [0.55e9, 0.21e9], [1.05e9, 0.62e9]];
    let mut orders: f64 = 10_200.0;
    let mut out = Vec::new();
    for name in names {
        if !out.is_empty() {
            for (r, region) in revenue.iter_mut().enumerate() {
                for (c, cell) in region.iter_mut().enumerate() {
                    let trend = if c == 1 { 0.06 } else { 0.01 };
                    let shock = if r == 1 {
                        rng.normal(-0.02, 0.07)
                    } else {
                        rng.normal(0.0, 0.06)
                    };
                    *cell = (*cell * (1.0 + trend + shock) / 500_000.0).round() * 500_000.0;
                }
            }
            orders = (orders * (1.0 + rng.normal(0.03, 0.05))).round();
        }
        let total: f64 = revenue.iter().flatten().sum();
        let returns = (orders * rng.normal(0.032, 0.006).clamp(0.015, 0.06)).round();
        out.push(Month {
            name: name.to_string(),
            revenue,
            orders,
            returns,
            new_customers: (orders * rng.normal(0.09, 0.01)).round(),
            target: (total * rng.normal(1.0, 0.05) / 50_000_000.0).round() * 50_000_000.0,
        });
    }
    out
}

fn change(now: f64, before: f64) -> f64 {
    ((now - before) / before * 1000.0).round() / 10.0
}

fn one_decimal(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// The facts for a month against the one before. Every number the report may use is here.
pub fn facts(now: &Month, before: &Month) -> Vec<Fact> {
    let mut out = Vec::new();
    let mut add = |id: &str, label: String, value: f64, kind: Kind, signed: bool| {
        out.push(Fact {
            id: id.to_string(),
            label,
            value,
            kind,
            signed,
        })
    };
    add(
        "revenue",
        "Doanh thu".into(),
        now.total(),
        Kind::Money,
        false,
    );
    add(
        "revenue_change",
        format!("Doanh thu so với {}", before.name),
        change(now.total(), before.total()),
        Kind::Percent,
        true,
    );
    add(
        "target_pct",
        "Doanh thu so với kế hoạch (% đạt)".into(),
        one_decimal(now.total() / now.target * 100.0),
        Kind::Percent,
        false,
    );
    for (r, name) in REGIONS.iter().enumerate() {
        add(
            &format!("region_{r}"),
            format!("Doanh thu {name}"),
            now.region(r),
            Kind::Money,
            false,
        );
        add(
            &format!("region_{r}_change"),
            format!("Doanh thu {name} so với {}", before.name),
            change(now.region(r), before.region(r)),
            Kind::Percent,
            true,
        );
    }
    for (c, name) in CHANNELS.iter().enumerate() {
        add(
            &format!("channel_{c}"),
            format!("Doanh thu kênh {name}"),
            now.channel(c),
            Kind::Money,
            false,
        );
        add(
            &format!("channel_{c}_change"),
            format!("Doanh thu kênh {name} so với {}", before.name),
            change(now.channel(c), before.channel(c)),
            Kind::Percent,
            true,
        );
        add(
            &format!("channel_{c}_share"),
            format!("Tỷ trọng kênh {name} trong doanh thu"),
            one_decimal(now.channel(c) / now.total() * 100.0),
            Kind::Percent,
            false,
        );
    }
    add(
        "orders",
        "Số đơn hàng".into(),
        now.orders,
        Kind::Count,
        false,
    );
    add(
        "orders_change",
        format!("Số đơn so với {}", before.name),
        change(now.orders, before.orders),
        Kind::Percent,
        true,
    );
    let aov = |m: &Month| (m.total() / m.orders).round();
    add(
        "aov",
        "Giá trị trung bình mỗi đơn".into(),
        aov(now),
        Kind::Money,
        false,
    );
    add(
        "aov_change",
        format!("Giá trị trung bình mỗi đơn so với {}", before.name),
        change(aov(now), aov(before)),
        Kind::Percent,
        true,
    );
    let rate = |m: &Month| one_decimal(m.returns / m.orders * 100.0);
    add(
        "return_rate",
        "Tỷ lệ đơn trả hàng".into(),
        rate(now),
        Kind::Percent,
        false,
    );
    add(
        "return_rate_change",
        format!("Tỷ lệ trả hàng so với {}", before.name),
        one_decimal(rate(now) - rate(before)),
        Kind::Points,
        true,
    );
    add(
        "new_customers",
        "Khách hàng mới".into(),
        now.new_customers,
        Kind::Count,
        false,
    );
    add(
        "new_customers_change",
        format!("Khách hàng mới so với {}", before.name),
        change(now.new_customers, before.new_customers),
        Kind::Percent,
        true,
    );
    out
}

// ---------------------------------------------------------------------------------------------
// Reading numbers back out of the text.

#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    /// The text as written, e.g. "4,8 tỷ".
    pub text: String,
    /// In đồng, percent, points or units.
    pub value: f64,
    /// Half of the last written digit, in the same unit: what rounding can explain.
    pub tolerance: f64,
    pub kind: Option<Kind>,
    /// Byte offset in the report.
    pub at: usize,
}

/// Every number in a report that should match a fact. Dates, years, month numbers and numbers
/// glued to letters ("5L", "A4") are left out.
pub fn written_numbers(report: &str) -> Vec<Written> {
    let pattern = Regex::new(
        r"(?i)(\d[\d.,]*\d|\d)(\s*(?:tỷ|triệu|tr|nghìn|ngàn|%|điểm phần trăm|điểm %|điểm|đồng|đ|đơn|khách)\b|\s*%)?",
    )
    .expect("regex");
    // Offsets are into the report itself, so slicing never splits a character.
    let lower = report;
    let mut out = Vec::new();
    for c in pattern.captures_iter(lower) {
        let whole = c.get(0).expect("match");
        let run = &c[1];
        let (start, end) = (whole.start(), c.get(1).expect("number").end());
        let next = lower[end..].chars().next();
        let before: String = lower[..start]
            .chars()
            .rev()
            .take(8)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if next.is_some_and(|ch| ch.is_alphabetic()) && c.get(2).is_none() {
            continue; // "5L", "A4"
        }
        if lower[..start].ends_with(|ch: char| ch.is_alphabetic()) {
            continue; // "A4", "i5"
        }
        let before = fold(&before);
        if before.trim_end().ends_with("thang")
            || before.trim_end().ends_with("ngay")
            || run.contains('/')
        {
            continue;
        }
        let Some(value) = parse_number(run) else {
            continue;
        };
        if (2000.0..=2100.0).contains(&value) && !run.contains(['.', ',']) {
            continue; // a year
        }
        if lower[end..].starts_with('/') || lower[..start].ends_with('/') {
            continue; // part of a date like 11/2026
        }
        let groups: Vec<&str> = run.split(['.', ',']).collect();
        let decimals = if groups.len() > 1 && groups[groups.len() - 1].len() != 3 {
            groups[groups.len() - 1].len() as i32
        } else {
            0
        };
        let half = 0.5 * 10f64.powi(-decimals);
        let suffix = c
            .get(2)
            .map(|m| m.as_str().trim().to_lowercase())
            .unwrap_or_default();
        let (scale, kind) = match suffix.as_str() {
            "tỷ" => (1e9, Some(Kind::Money)),
            "triệu" | "tr" => (1e6, Some(Kind::Money)),
            "nghìn" | "ngàn" => (1e3, None),
            "%" => (1.0, Some(Kind::Percent)),
            s if s.starts_with("điểm") => (1.0, Some(Kind::Points)),
            "đồng" | "đ" => (1.0, Some(Kind::Money)),
            "đơn" | "khách" => (1.0, Some(Kind::Count)),
            _ => (1.0, None),
        };
        out.push(Written {
            text: report[start..whole.end()].trim().to_string(),
            value: value * scale,
            tolerance: half * scale,
            kind,
            at: start,
        });
    }
    out
}

fn kinds_match(written: Option<Kind>, fact: Kind) -> bool {
    match written {
        None => true,
        // "tăng 0,9%" for a rate change is loose but common; accept it.
        Some(Kind::Percent) => matches!(fact, Kind::Percent | Kind::Points),
        Some(k) => k == fact,
    }
}

/// The facts a written number can be: same kind, and equal once rounded as written.
pub fn matching<'f>(w: &Written, facts: &'f [Fact]) -> Vec<&'f Fact> {
    facts
        .iter()
        .filter(|f| {
            kinds_match(w.kind, f.kind) && (f.value.abs() - w.value).abs() <= w.tolerance + 1e-9
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    /// A number no fact explains.
    Unknown(String),
    /// "tăng" or "giảm" disagrees with the change it describes.
    Direction {
        number: String,
        fact: String,
    },
    /// A fact the report must state is missing.
    Missing(String),
    TooLong(usize),
}

impl Problem {
    pub fn describe(&self) -> String {
        match self {
            Problem::Unknown(n) => {
                format!("\"{n}\" is not in the facts (do not calculate; use the facts as given)")
            }
            Problem::Direction { number, fact } => format!(
                "\"{number}\": the words around it say the opposite of what happened to \"{fact}\" (use tăng for an increase, giảm for a decrease)"
            ),
            Problem::Missing(label) => format!("the report must state: {label}"),
            Problem::TooLong(words) => format!("{words} words; keep it under 180"),
        }
    }
}

/// Clauses: sentences split further at commas, semicolons and "trong khi" / "nhưng" / "còn".
fn clauses(report: &str) -> Vec<(usize, usize)> {
    let splitter =
        Regex::new(r"[.;,\n!?]|\btrong khi\b|\bnhưng\b|\bcòn\b|\bwhile\b").expect("regex");
    let mut out = Vec::new();
    let mut start = 0;
    for m in splitter.find_iter(report) {
        // A comma or dot between digits is part of a number.
        let prev = report[..m.start()].chars().last();
        let next = report[m.end()..].chars().next();
        if prev.is_some_and(|c| c.is_ascii_digit()) && next.is_some_and(|c| c.is_ascii_digit()) {
            continue;
        }
        out.push((start, m.start()));
        start = m.end();
    }
    out.push((start, report.len()));
    out
}

pub const REQUIRED: [&str; 2] = ["revenue", "revenue_change"];

pub fn check(report: &str, facts: &[Fact]) -> Vec<Problem> {
    let mut problems = Vec::new();
    let words = report.split_whitespace().count();
    if words > 180 {
        problems.push(Problem::TooLong(words));
    }
    let numbers = written_numbers(report);
    let mut used: Vec<&str> = Vec::new();
    let spans = clauses(report);
    let up_words = Regex::new(r"\b(tang|cao hon|vuot)\b").expect("regex");
    let down_words = Regex::new(r"\b(giam|thap hon|sut)\b").expect("regex");
    for w in &numbers {
        let found = matching(w, facts);
        if found.is_empty() {
            problems.push(Problem::Unknown(w.text.clone()));
            continue;
        }
        used.extend(found.iter().map(|f| f.id.as_str()));
        // Direction: only when every fact the number could be is a change with the same sign.
        let signs: Vec<f64> = found
            .iter()
            .filter(|f| f.signed)
            .map(|f| f.value.signum())
            .collect();
        if signs.len() != found.len() || signs.iter().any(|s| *s != signs[0]) || signs[0] == 0.0 {
            continue;
        }
        let (a, b) = spans
            .iter()
            .copied()
            .find(|(a, b)| *a <= w.at && w.at < *b)
            .unwrap_or((0, report.len()));
        let clause = fold(&report[a..b]);
        let up = up_words.is_match(&clause);
        let down = down_words.is_match(&clause);
        let wrong = (signs[0] > 0.0 && down && !up) || (signs[0] < 0.0 && up && !down);
        if wrong {
            problems.push(Problem::Direction {
                number: w.text.clone(),
                fact: found[0].label.clone(),
            });
        }
    }
    for id in REQUIRED {
        if !used.contains(&id) {
            let label = facts
                .iter()
                .find(|f| f.id == id)
                .map_or(id.to_string(), |f| f.label.clone());
            problems.push(Problem::Missing(label));
        }
    }
    problems
}

// ---------------------------------------------------------------------------------------------
// Writing.

pub const SYSTEM: &str = "You write the monthly sales report for the management team of a household-goods \
distributor, in Vietnamese. Three short paragraphs: the month overall (revenue, change, against plan), regions \
and channels, and what to watch. At most 150 words, plain text, no headings or lists.
Use only numbers from the facts list. Write them as shown, or rounded to fewer decimals (4,82 tỷ → 4,8 tỷ). \
Do not calculate any new number: no differences, sums or ratios that are not listed. Use \"tăng\" for an \
increase and \"giảm\" for a decrease.";

pub fn facts_text(month: &str, facts: &[Fact]) -> String {
    let lines: Vec<String> = facts
        .iter()
        .map(|f| format!("- {}: {}", f.label, f.shown()))
        .collect();
    format!("Facts for {month}:\n{}", lines.join("\n"))
}

pub struct Draft {
    pub first: String,
    pub first_problems: Vec<Problem>,
    pub last: String,
    pub last_problems: Vec<Problem>,
    pub rewritten: bool,
}

/// Write, check, and rewrite once if the check finds problems.
pub fn write_report(llm: &dyn Llm, month: &str, facts: &[Fact]) -> Result<Draft, Error> {
    let brief = facts_text(month, facts);
    let first = ask_text(llm, SYSTEM, &brief, Effort::Medium)?
        .trim()
        .to_string();
    let first_problems = check(&first, facts);
    if first_problems.is_empty() {
        return Ok(Draft {
            last: first.clone(),
            first,
            first_problems,
            last_problems: Vec::new(),
            rewritten: false,
        });
    }
    let listed: Vec<String> = first_problems
        .iter()
        .map(|p| format!("- {}", p.describe()))
        .collect();
    let retry = format!(
        "{brief}\n\nYour draft:\n{first}\n\nA check found these problems:\n{}\nRewrite the whole report, fixing them. Use only the facts above.",
        listed.join("\n")
    );
    let last = ask_text(llm, SYSTEM, &retry, Effort::Medium)?
        .trim()
        .to_string();
    let last_problems = check(&last, facts);
    Ok(Draft {
        first,
        first_problems,
        last,
        last_problems,
        rewritten: true,
    })
}

/// Change one written number by `factor`, keeping its format, to test that the check notices.
pub fn mutate(report: &str, w: &Written, factor: f64) -> String {
    let number_end = w.at
        + w.text
            .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
            .unwrap_or(w.text.len());
    let run = &report[w.at..number_end];
    let groups: Vec<&str> = run.split(['.', ',']).collect();
    let decimals = if groups.len() > 1 && groups[groups.len() - 1].len() != 3 {
        groups[groups.len() - 1].len()
    } else {
        0
    };
    let value = parse_number(run).unwrap_or(0.0) * factor;
    let replacement = if decimals > 0 {
        decimal(value, decimals)
    } else if run.contains(['.', ',']) {
        group_thousands(value.round() as i64)
    } else {
        format!("{}", value.round() as i64)
    };
    format!(
        "{}{}{}",
        &report[..w.at],
        replacement,
        &report[number_end..]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (Vec<Month>, Vec<Fact>) {
        let m = months(2026);
        let f = facts(&m[3], &m[2]);
        (m, f)
    }

    fn get<'f>(facts: &'f [Fact], id: &str) -> &'f Fact {
        facts.iter().find(|f| f.id == id).unwrap()
    }

    fn honest_report(facts: &[Fact]) -> String {
        let rev = get(facts, "revenue");
        let ch = get(facts, "revenue_change");
        let word = if ch.value >= 0.0 { "tăng" } else { "giảm" };
        format!(
            "Doanh thu tháng 11/2026 đạt {} đồng, {word} {}% so với tháng trước, đạt {}% kế hoạch.",
            money_words(rev.value),
            decimal(ch.value.abs(), 1),
            decimal(get(facts, "target_pct").value, 1)
        )
    }

    #[test]
    fn facts_are_computed_from_the_data() {
        let (m, f) = sample();
        assert_eq!(get(&f, "revenue").value, m[3].total());
        let shares = get(&f, "channel_0_share").value + get(&f, "channel_1_share").value;
        assert!((shares - 100.0).abs() <= 0.1);
        assert!(get(&f, "revenue_change").signed && !get(&f, "revenue").signed);
    }

    #[test]
    fn reads_vietnamese_numbers_with_their_rounding() {
        let w = written_numbers(
            "Doanh thu 4,8 tỷ đồng, tăng 12,5%; 12.480 đơn, tỷ lệ trả hàng tăng 0,9 điểm phần trăm.",
        );
        let got: Vec<(f64, Option<Kind>)> = w.iter().map(|w| (w.value, w.kind)).collect();
        assert_eq!(
            got,
            vec![
                (4.8e9, Some(Kind::Money)),
                (12.5, Some(Kind::Percent)),
                (12_480.0, Some(Kind::Count)),
                (0.9, Some(Kind::Points))
            ]
        );
        assert!((w[0].tolerance - 0.05e9).abs() < 1.0);
        // Dates, years, month numbers and product sizes are not facts.
        assert!(
            written_numbers("Báo cáo tháng 11/2026, ngày 5, năm 2026, giấy A4, nồi 5L.").is_empty()
        );
    }

    #[test]
    fn an_honest_report_passes() {
        let (_, f) = sample();
        let report = honest_report(&f);
        assert_eq!(check(&report, &f), vec![], "{report}");
    }

    #[test]
    fn wrong_numbers_and_directions_are_caught() {
        let (_, f) = sample();
        let report = honest_report(&f);
        // Every number changed by 10% is caught.
        for w in written_numbers(&report) {
            let changed = mutate(&report, &w, 1.1);
            assert!(
                check(&changed, &f)
                    .iter()
                    .any(|p| matches!(p, Problem::Unknown(_))),
                "{changed}"
            );
        }
        // Flipping the direction word is caught.
        let flipped = if report.contains("tăng") {
            report.replacen("tăng", "giảm", 1)
        } else {
            report.replacen("giảm", "tăng", 1)
        };
        assert!(
            check(&flipped, &f)
                .iter()
                .any(|p| matches!(p, Problem::Direction { .. })),
            "{flipped}"
        );
        // A calculated difference is not a fact.
        let rev = get(&f, "revenue").value;
        let extra = format!(
            "{report} Tăng thêm {} so với tháng trước.",
            money_words(rev * 0.0731)
        );
        assert!(
            check(&extra, &f)
                .iter()
                .any(|p| matches!(p, Problem::Unknown(_)))
        );
        // Missing the required facts.
        assert!(
            check("Tháng này bán tốt.", &f)
                .iter()
                .any(|p| matches!(p, Problem::Missing(_)))
        );
    }

    #[test]
    fn a_draft_with_a_wrong_number_is_rewritten_once_then_left_to_a_person() {
        use czai::llm::Scripted;
        let (_, f) = sample();
        let good = honest_report(&f);
        let bad = mutate(&good, &written_numbers(&good)[0], 1.1);
        let llm = Scripted::new().text(bad.clone()).text(good.clone());
        let draft = write_report(&llm, "tháng 11/2026", &f).unwrap();
        assert!(draft.rewritten && draft.last_problems.is_empty());
        assert!(
            llm.requests()[1]
                .user_text()
                .contains("is not in the facts")
        );
        let llm = Scripted::new().text(bad.clone()).text(bad);
        let draft = write_report(&llm, "tháng 11/2026", &f).unwrap();
        assert!(
            !draft.last_problems.is_empty(),
            "still wrong: a person decides"
        );
    }

    #[test]
    fn several_changes_in_one_sentence_are_checked_clause_by_clause() {
        let facts = vec![
            Fact {
                id: "revenue".into(),
                label: "Doanh thu".into(),
                value: 4.8235e9,
                kind: Kind::Money,
                signed: false,
            },
            Fact {
                id: "revenue_change".into(),
                label: "Doanh thu so với tháng trước".into(),
                value: 12.5,
                kind: Kind::Percent,
                signed: true,
            },
            Fact {
                id: "a".into(),
                label: "Miền Nam".into(),
                value: 21.0,
                kind: Kind::Percent,
                signed: true,
            },
            Fact {
                id: "b".into(),
                label: "Miền Trung".into(),
                value: -4.2,
                kind: Kind::Percent,
                signed: true,
            },
        ];
        let ok =
            "Doanh thu 4,82 tỷ, tăng 12,5%. Miền Nam tăng 21%, trong khi Miền Trung giảm 4,2%.";
        assert_eq!(check(ok, &facts), vec![]);
        let bad = "Doanh thu 4,82 tỷ, tăng 12,5%. Miền Nam tăng 21%, Miền Trung cũng tăng 4,2%.";
        assert_eq!(check(bad, &facts).len(), 1);
    }
}
