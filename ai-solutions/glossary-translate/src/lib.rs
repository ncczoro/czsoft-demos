//! Translation with the company glossary enforced. The model translates; code checks that every
//! glossary term, number, date and time made it into the English, asks once more with the
//! problems listed, and flags what is still wrong for a person.

use czai::llm::{Effort, Error, Llm, Request};
use czai::text::{fold, parse_number};
use regex::{Captures, Regex};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::LazyLock;

// ---------------------------------------------------------------------------------------------
// The glossary.

/// One glossary entry.
#[derive(Clone, Debug, PartialEq)]
pub struct Term {
    pub vi: String,
    pub en: String,
    /// Translations people often use instead, named in the problem when the English term is
    /// missing.
    pub avoid: Vec<String>,
}

/// Read a glossary: one entry per line, tab-separated, lines starting with # skipped.
pub fn parse_glossary(text: &str) -> Vec<Term> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let mut cols = l.split('\t');
            let vi = cols.next()?.trim().to_string();
            let en = cols.next()?.trim().to_string();
            let avoid = cols
                .next()
                .map(|a| {
                    a.split('|')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            Some(Term { vi, en, avoid })
        })
        .collect()
}

/// The company glossary in `data/glossary.tsv`.
pub fn glossary() -> Vec<Term> {
    parse_glossary(include_str!("../data/glossary.tsv"))
}

/// Folded text with punctuation as spaces and a space at each end, so " term " finds whole words.
fn padded(text: &str) -> String {
    let f: String = fold(text)
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    format!(" {} ", f.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// The glossary terms in a Vietnamese text, in glossary order. Case and accents are ignored
/// ("hoá đơn" is "hóa đơn"), and where terms overlap the longest wins: "miễn phí vận chuyển"
/// asks for "free shipping", not "shipping fee".
pub fn terms_in<'a>(source: &str, glossary: &'a [Term]) -> Vec<&'a Term> {
    let text = padded(source);
    let mut found: Vec<(usize, usize, usize)> = Vec::new(); // start, end, glossary index
    for (g, term) in glossary.iter().enumerate() {
        let needle = padded(&term.vi);
        let mut from = 0;
        while let Some(at) = text[from..].find(&needle) {
            let start = from + at;
            found.push((start, start + needle.len(), g));
            from = start + 1; // the needle starts with a space, one byte
        }
    }
    found.sort_by_key(|&(s, e, g)| (std::cmp::Reverse(e - s), s, g));
    let mut taken: Vec<(usize, usize)> = Vec::new();
    let mut out: Vec<usize> = Vec::new();
    for (s, e, g) in found {
        // Compare without the padding spaces, which neighbours share.
        if taken
            .iter()
            .any(|&(ts, te)| s + 1 < te - 1 && ts + 1 < e - 1)
        {
            continue;
        }
        taken.push((s, e));
        if !out.contains(&g) {
            out.push(g);
        }
    }
    out.sort_unstable();
    out.into_iter().map(|g| &glossary[g]).collect()
}

/// Whether English text uses a term: whole words, any case, plural or possessive allowed.
pub fn uses(text: &str, term: &str) -> bool {
    let hay = text.to_lowercase();
    let needle = term.to_lowercase();
    if needle.is_empty() {
        return false;
    }
    let mut from = 0;
    while let Some(at) = hay[from..].find(&needle) {
        let start = from + at;
        let rest = &hay[start + needle.len()..];
        let rest = ["'s", "’s", "es", "s"]
            .iter()
            .find_map(|s| rest.strip_prefix(s))
            .unwrap_or(rest);
        let before = hay[..start].chars().next_back();
        if before.is_none_or(|c| !c.is_alphanumeric())
            && rest.chars().next().is_none_or(|c| !c.is_alphanumeric())
        {
            return true;
        }
        from = start + hay[start..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

// ---------------------------------------------------------------------------------------------
// Numbers, dates and times, read the same way in Vietnamese and English.

/// What must survive a translation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    /// (day, month, year), year 0 when it is not written.
    pub dates: Vec<(u32, u32, u32)>,
    /// Minutes after midnight.
    pub times: Vec<u32>,
    /// Hundredths, with the scale word applied: "2 triệu", "2 million" and "2,000,000" are equal.
    pub numbers: Vec<i64>,
}

const MONTH: &str = r"(january|february|march|april|may|june|july|august|september|october|november|december|jan|feb|mar|apr|jun|jul|aug|sept|sep|oct|nov|dec)\.?";
const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

static FULL_DATE: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(\d{1,2})[/.-](\d{1,2})[/.-](\d{4})\b"));
static VI_DATE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)ngày\s+(\d{1,2})\s+tháng\s+(\d{1,2})(?:\s+năm\s+(\d{4}))?"));
static EN_DAY_MONTH: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i)\b(\d{{1,2}})(?:st|nd|rd|th)?\s+(?:of\s+)?{MONTH}(?:,?\s+(\d{{4}}))?\b"
    ))
});
static EN_MONTH_DAY: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i)\b{MONTH}\s+(\d{{1,2}})(?:st|nd|rd|th)?(?:,?\s+(\d{{4}}))?\b"
    ))
});
static SHORT_DATE: LazyLock<Regex> = LazyLock::new(|| re(r"\b(\d{1,2})/(\d{1,2})\b"));
static CLOCK: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(\d{1,2})(?::|h)(\d{2})(?:\s*([ap])\.?\s?m\b\.?)?"));
static HOUR: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(\d{1,2})(?:h\b|\s*([ap])\.?\s?m\b\.?)"));
static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)(\d+(?:[.,]\d+)*)(?:\s*(nghìn|ngàn|nghin|ngan|triệu|trieu|tỷ|tỉ|thousand|million|billion|k|tr)\b)?",
    )
});

fn num(c: &Captures, i: usize) -> u32 {
    c.get(i).and_then(|m| m.as_str().parse().ok()).unwrap_or(0)
}

fn month(word: &str) -> u32 {
    let w = word.to_lowercase();
    MONTHS
        .iter()
        .position(|m| w.starts_with(m))
        .map_or(0, |i| i as u32 + 1)
}

fn clock(hour: u32, minute: u32, half: Option<&str>) -> u32 {
    let hour = match half.map(str::to_lowercase).as_deref() {
        Some("p") if hour < 12 => hour + 12,
        Some("a") if hour == 12 => 0,
        _ => hour,
    };
    hour * 60 + minute
}

/// Run a pattern, record what each match says and blank it out for the patterns after it.
fn take<T>(text: &str, pattern: &Regex, read: impl Fn(&Captures) -> T, out: &mut Vec<T>) -> String {
    pattern
        .replace_all(text, |c: &Captures| {
            out.push(read(c));
            " "
        })
        .into_owned()
}

/// The dates, times and numbers in a text, Vietnamese or English.
pub fn facts(text: &str) -> Facts {
    let mut f = Facts::default();
    let mut t = take(
        text,
        &FULL_DATE,
        |c| (num(c, 1), num(c, 2), num(c, 3)),
        &mut f.dates,
    );
    t = take(
        &t,
        &VI_DATE,
        |c| (num(c, 1), num(c, 2), num(c, 3)),
        &mut f.dates,
    );
    t = take(
        &t,
        &EN_DAY_MONTH,
        |c| (num(c, 1), month(&c[2]), num(c, 3)),
        &mut f.dates,
    );
    t = take(
        &t,
        &EN_MONTH_DAY,
        |c| (num(c, 2), month(&c[1]), num(c, 3)),
        &mut f.dates,
    );
    t = take(&t, &SHORT_DATE, |c| (num(c, 1), num(c, 2), 0), &mut f.dates);
    t = take(
        &t,
        &CLOCK,
        |c| clock(num(c, 1), num(c, 2), c.get(3).map(|m| m.as_str())),
        &mut f.times,
    );
    t = take(
        &t,
        &HOUR,
        |c| clock(num(c, 1), 0, c.get(2).map(|m| m.as_str())),
        &mut f.times,
    );
    for c in NUMBER.captures_iter(&t) {
        let Some(value) = parse_number(&c[1]) else {
            continue;
        };
        let scale = match c.get(2).map(|m| fold(m.as_str())).as_deref() {
            Some("nghin" | "ngan" | "thousand" | "k") => 1e3,
            Some("trieu" | "million" | "tr") => 1e6,
            Some("ty" | "ti" | "billion") => 1e9,
            _ => 1.0,
        };
        f.numbers.push((value * scale * 100.0).round() as i64);
    }
    f
}

fn show_date(&(d, m, y): &(u32, u32, u32)) -> String {
    if y == 0 {
        format!("the date {d:02}/{m:02}")
    } else {
        format!("the date {d:02}/{m:02}/{y}")
    }
}

fn show_time(t: &u32) -> String {
    format!("the time {:02}:{:02}", t / 60, t % 60)
}

/// "12,650,000" or "1.5", from hundredths.
fn show_number(n: &i64) -> String {
    let whole = (n / 100).unsigned_abs().to_string();
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(c);
    }
    let sign = if *n < 0 { "-" } else { "" };
    let cents = n.unsigned_abs() % 100;
    let decimals = if cents == 0 {
        String::new()
    } else {
        format!(".{cents:02}").trim_end_matches('0').to_string()
    };
    format!("the number {sign}{grouped}{decimals}")
}

/// What is in `a` and not in `b`, counting repeats.
fn missing_from<T: Ord + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let mut count: BTreeMap<&T, i32> = BTreeMap::new();
    for x in a {
        *count.entry(x).or_default() += 1;
    }
    for x in b {
        *count.entry(x).or_default() -= 1;
    }
    count
        .into_iter()
        .flat_map(|(x, n)| std::iter::repeat_n(x.clone(), n.max(0) as usize))
        .collect()
}

// ---------------------------------------------------------------------------------------------
// The check.

#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    /// A glossary term is not used. `instead` is a translation to avoid that was used.
    Term {
        vi: String,
        en: String,
        instead: Option<String>,
    },
    /// A date, time or number in the source that is not in the translation.
    Missing(String),
    /// A date, time or number in the translation that is not in the source.
    Added(String),
    /// A number written the Vietnamese way in English: "30.000" reads as thirty.
    Format(String),
    /// Most of the words are still Vietnamese.
    NotTranslated,
    Empty,
}

impl Problem {
    pub fn describe(&self) -> String {
        match self {
            Problem::Term {
                vi,
                en,
                instead: Some(x),
            } => format!("\"{vi}\" must be translated as \"{en}\", not \"{x}\""),
            Problem::Term {
                vi,
                en,
                instead: None,
            } => format!("\"{vi}\" must be translated as \"{en}\""),
            Problem::Missing(x) => format!("{x} is in the source but not in the translation"),
            Problem::Added(x) => format!("{x} is in the translation but not in the source"),
            Problem::Format(x) => {
                let english: String = x
                    .chars()
                    .map(|c| match c {
                        '.' => ',',
                        ',' => '.',
                        c => c,
                    })
                    .collect();
                format!("\"{x}\" is written the Vietnamese way: write {english} in English")
            }
            Problem::NotTranslated => "most of it is still in Vietnamese".into(),
            Problem::Empty => "the translation is empty".into(),
        }
    }
}

/// "30.000" and "1,5": thousands with dots, decimals with a comma.
static VI_GROUPS: LazyLock<Regex> = LazyLock::new(|| re(r"\b\d{1,3}(?:\.\d{3})+\b"));
static VI_DECIMAL: LazyLock<Regex> = LazyLock::new(|| re(r"\b\d+,\d{1,2}\b"));
static EN_GROUPS: LazyLock<Regex> = LazyLock::new(|| re(r"\b\d{1,3}(?:,\d{3})+\b"));

/// The share of words with Vietnamese letters or tone marks.
fn vietnamese_share(text: &str) -> f64 {
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|w| w.chars().any(char::is_alphabetic))
        .collect();
    if words.len() < 4 {
        return 0.0;
    }
    let vi = words.iter().filter(|w| fold(w) != w.to_lowercase()).count();
    vi as f64 / words.len() as f64
}

/// Everything wrong with a translation that code can tell.
pub fn check(source: &str, translation: &str, glossary: &[Term]) -> Vec<Problem> {
    let t = translation.trim();
    if t.is_empty() {
        return vec![Problem::Empty];
    }
    let mut out = Vec::new();
    for term in terms_in(source, glossary) {
        if !uses(t, &term.en) {
            out.push(Problem::Term {
                vi: term.vi.clone(),
                en: term.en.clone(),
                instead: term.avoid.iter().find(|a| uses(t, a)).cloned(),
            });
        }
    }
    let (a, b) = (facts(source), facts(t));
    let mut push = |missing: Vec<String>, added: Vec<String>| {
        out.extend(missing.into_iter().map(Problem::Missing));
        out.extend(added.into_iter().map(Problem::Added));
    };
    push(
        missing_from(&a.dates, &b.dates)
            .iter()
            .map(show_date)
            .collect(),
        missing_from(&b.dates, &a.dates)
            .iter()
            .map(show_date)
            .collect(),
    );
    push(
        missing_from(&a.times, &b.times)
            .iter()
            .map(show_time)
            .collect(),
        missing_from(&b.times, &a.times)
            .iter()
            .map(show_time)
            .collect(),
    );
    push(
        missing_from(&a.numbers, &b.numbers)
            .iter()
            .map(show_number)
            .collect(),
        missing_from(&b.numbers, &a.numbers)
            .iter()
            .map(show_number)
            .collect(),
    );
    let undated = FULL_DATE.replace_all(t, " ");
    for m in VI_GROUPS
        .find_iter(&undated)
        .chain(VI_DECIMAL.find_iter(&undated))
    {
        out.push(Problem::Format(m.as_str().to_string()));
    }
    if vietnamese_share(t) > 0.3 {
        out.push(Problem::NotTranslated);
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Translating.

/// What you get by asking for a translation and nothing else.
pub const PLAIN: &str =
    "Translate the Vietnamese text into English. Reply with the translation only.";

/// The instructions with the glossary terms found in the text.
pub fn glossary_system(terms: &[&Term]) -> String {
    let mut s = String::from(
        "You translate Vietnamese business text into English. Reply with the English translation \
         only, with no notes.\n",
    );
    if !terms.is_empty() {
        s.push_str("Use these translations for these terms, exactly as written:\n");
        for t in terms {
            s.push_str(&format!("- \"{}\" → \"{}\"\n", t.vi, t.en));
        }
    }
    s.push_str(
        "Keep product names, codes and phone numbers as written. Keep every amount, number and \
         percentage. Write dates as DD/MM/YYYY and times as HH:MM.",
    );
    s
}

/// The reply without a label or quotes around it.
pub fn clean(reply: &str) -> String {
    let mut s = reply.trim();
    for label in ["English translation:", "Translation:", "English:"] {
        if let Some(rest) = s.strip_prefix(label) {
            s = rest.trim();
        }
    }
    s.trim_matches(|c| c == '"' || c == '“' || c == '”')
        .trim()
        .to_string()
}

/// A translation with the plain instruction.
pub fn translate_plain(llm: &dyn Llm, source: &str) -> Result<String, Error> {
    let request = Request::new(PLAIN).user(source).effort(Effort::Low);
    Ok(clean(&llm.complete(&request)?.text()))
}

#[derive(Clone, Debug)]
pub struct Translation {
    pub first: String,
    pub first_problems: Vec<Problem>,
    pub last: String,
    /// Empty when the translation can be used; otherwise a person should look.
    pub last_problems: Vec<Problem>,
    pub retried: bool,
}

/// Translate with the glossary, check, and if anything is wrong ask once more with the problems.
pub fn translate(llm: &dyn Llm, source: &str, glossary: &[Term]) -> Result<Translation, Error> {
    let system = glossary_system(&terms_in(source, glossary));
    let request = Request::new(system.clone())
        .user(source)
        .effort(Effort::Low);
    let first = clean(&llm.complete(&request)?.text());
    let first_problems = check(source, &first, glossary);
    if first_problems.is_empty() {
        return Ok(Translation {
            last: first.clone(),
            first,
            first_problems,
            last_problems: Vec::new(),
            retried: false,
        });
    }
    let list: String = first_problems
        .iter()
        .map(|p| format!("- {}\n", p.describe()))
        .collect();
    let again = Request::new(system)
        .user(format!(
            "{source}\n\nYour translation was:\n{first}\n\nFix these problems:\n{list}Reply with \
             the whole corrected English translation only."
        ))
        .effort(Effort::Low);
    let last = clean(&llm.complete(&again)?.text());
    let last_problems = check(source, &last, glossary);
    Ok(Translation {
        first,
        first_problems,
        last,
        last_problems,
        retried: true,
    })
}

// ---------------------------------------------------------------------------------------------
// Test texts and planted mistakes.

pub struct Text {
    pub id: String,
    pub vi: String,
    /// A reference translation written by hand.
    pub en: String,
}

/// The 20 texts in `data/texts.json`.
pub fn texts() -> Vec<Text> {
    let v: Value = serde_json::from_str(include_str!("../data/texts.json")).expect("texts.json");
    v.as_array()
        .expect("a list")
        .iter()
        .map(|t| Text {
            id: t["id"].as_str().unwrap_or_default().into(),
            vi: t["vi"].as_str().unwrap_or_default().into(),
            en: t["en"].as_str().unwrap_or_default().into(),
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mistake {
    Digit,
    Term,
    MonthFirst,
    VietnameseFormat,
    LeftInVietnamese,
}

impl Mistake {
    pub const ALL: [Mistake; 5] = [
        Mistake::Digit,
        Mistake::Term,
        Mistake::MonthFirst,
        Mistake::VietnameseFormat,
        Mistake::LeftInVietnamese,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Mistake::Digit => "a digit changed (1,024 → 1,025)",
            Mistake::Term => "a glossary term replaced by a common alternative",
            Mistake::MonthFirst => "a date written month first (15/01 → 01/15)",
            Mistake::VietnameseFormat => {
                "a number written the Vietnamese way (12,650,000 → 12.650.000)"
            }
            Mistake::LeftInVietnamese => "the text left in Vietnamese",
        }
    }
}

static DIGITS: LazyLock<Regex> = LazyLock::new(|| re(r"\d+"));

/// A reference translation with one planted mistake, or None when it does not apply.
pub fn plant(text: &Text, mistake: Mistake, glossary: &[Term]) -> Option<String> {
    let en = &text.en;
    match mistake {
        Mistake::Digit => {
            let m = DIGITS.find(en)?;
            let last = m.end() - 1;
            let d = en[last..=last].parse::<u32>().ok()?;
            Some(format!(
                "{}{}{}",
                &en[..last],
                (d + 1) % 10,
                &en[last + 1..]
            ))
        }
        Mistake::Term => {
            let term = terms_in(&text.vi, glossary)
                .into_iter()
                .find(|t| !t.avoid.is_empty())?;
            // Every occurrence: a term used once passes, however the others are translated.
            let pattern = re(&format!("(?i){}", regex::escape(&term.en)));
            pattern.is_match(en).then(|| {
                pattern
                    .replace_all(en, regex::NoExpand(&term.avoid[0]))
                    .into_owned()
            })
        }
        Mistake::MonthFirst => {
            let c = FULL_DATE.captures(en)?;
            if c[1] == c[2] {
                return None;
            }
            let whole = c.get(0)?;
            Some(format!(
                "{}{}/{}/{}{}",
                &en[..whole.start()],
                &c[2],
                &c[1],
                &c[3],
                &en[whole.end()..]
            ))
        }
        Mistake::VietnameseFormat => {
            let m = EN_GROUPS.find(en)?;
            Some(format!(
                "{}{}{}",
                &en[..m.start()],
                m.as_str().replace(',', "."),
                &en[m.end()..]
            ))
        }
        Mistake::LeftInVietnamese => Some(text.vi.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    #[test]
    fn glossary_terms_are_found_and_the_longest_wins() {
        let g = glossary();
        let found = |s: &str| {
            terms_in(s, &g)
                .iter()
                .map(|t| t.en.as_str())
                .collect::<Vec<_>>()
        };
        // Old-style tone placement ("hoá") and capitals are the same term.
        assert_eq!(found("Hoá Đơn Điện Tử đã gửi"), ["e-invoice"]);
        assert_eq!(
            found("Đơn đặt hàng được miễn phí vận chuyển"),
            ["purchase order", "free shipping"]
        );
        assert_eq!(found("Phí vận chuyển là 30.000 đồng"), ["shipping fee"]);
        // Whole words only: "không nợ" is not "công nợ".
        assert!(found("Quý khách không nợ gì").is_empty());
        assert!(uses("Loyalty members get 5%", "loyalty member"));
        assert!(!uses("tax identification number", "tax ID"));
        assert!(!uses("private", "VAT"));
    }

    #[test]
    fn numbers_dates_and_times_read_the_same_in_both_languages() {
        let vi = facts("Tổng 12.650.000 đồng, hạn 15/01/2027 lúc 17h00, chiết khấu 1,5%.");
        let en = facts("Total VND 12,650,000, due 15 January 2027 at 5 p.m., 1.5% discount.");
        assert_eq!(vi, en);
        assert_eq!(vi.dates, [(15, 1, 2027)]);
        assert_eq!(vi.times, [17 * 60]);
        assert_eq!(facts("2 triệu").numbers, facts("2 million").numbers);
        assert_eq!(facts("2 triệu").numbers, facts("VND 2,000,000").numbers);
        assert_eq!(
            facts("8h00 đến 17h30").times,
            facts("8:00 am to 5:30 pm").times
        );
        // "kg" is not "k", and "12 months" is not a date.
        assert_eq!(facts("1.500 kg").numbers, [150_000]);
        assert!(facts("12 months").dates.is_empty());
    }

    #[test]
    fn each_kind_of_problem_is_reported() {
        let g = glossary();
        let source = "Hóa đơn điện tử ngày 15/01/2027, tổng 12.650.000 đồng.";
        assert!(
            check(
                source,
                "E-invoice dated 15/01/2027, total VND 12,650,000.",
                &g
            )
            .is_empty()
        );
        let problems = check(
            source,
            "Electronic invoice dated 01/15/2027, total VND 1,265,000.",
            &g,
        );
        assert_eq!(
            problems,
            [
                Problem::Term {
                    vi: "hóa đơn điện tử".into(),
                    en: "e-invoice".into(),
                    instead: Some("electronic invoice".into())
                },
                Problem::Missing("the date 15/01/2027".into()),
                Problem::Added("the date 01/15/2027".into()),
                Problem::Missing("the number 12,650,000".into()),
                Problem::Added("the number 1,265,000".into()),
            ]
        );
        assert_eq!(
            check(
                source,
                "E-invoice dated 15/01/2027, total VND 12.650.000.",
                &g
            ),
            [Problem::Format("12.650.000".into())]
        );
        assert_eq!(
            Problem::Format("1,5".into()).describe(),
            "\"1,5\" is written the Vietnamese way: write 1.5 in English"
        );
        assert!(check(source, source, &g).contains(&Problem::NotTranslated));
        assert_eq!(check(source, "  ", &g), [Problem::Empty]);
    }

    #[test]
    fn every_reference_translation_passes_and_every_planted_mistake_is_caught() {
        let g = glossary();
        for t in texts() {
            assert_eq!(check(&t.vi, &t.en, &g), [], "{}", t.id);
            for m in Mistake::ALL {
                if let Some(wrong) = plant(&t, m, &g) {
                    assert!(!check(&t.vi, &wrong, &g).is_empty(), "{} {m:?}", t.id);
                }
            }
        }
    }

    #[test]
    fn a_flagged_translation_is_retried_once_with_the_problems() {
        let g = glossary();
        let source = "Hóa đơn điện tử tổng 12.650.000 đồng.";
        let llm = Scripted::new()
            .text("Translation: \"The electronic invoice totals VND 1,265,000.\"")
            .text("The e-invoice totals VND 12,650,000.");
        let t = translate(&llm, source, &g).unwrap();
        assert!(t.retried);
        assert_eq!(t.first, "The electronic invoice totals VND 1,265,000.");
        assert_eq!(t.first_problems.len(), 3);
        assert!(t.last_problems.is_empty());
        let asked = llm.requests();
        assert!(
            asked[0]
                .system
                .contains("\"hóa đơn điện tử\" → \"e-invoice\"")
        );
        let again = asked[1].user_text();
        assert!(again.contains("must be translated as \"e-invoice\", not \"electronic invoice\""));
        assert!(again.contains("the number 12,650,000 is in the source"));
    }

    #[test]
    fn still_wrong_after_one_retry_goes_to_a_person() {
        let g = glossary();
        let llm = Scripted::new()
            .text("The electronic invoice.")
            .text("The electronic invoice, again.");
        let t = translate(&llm, "Hóa đơn điện tử.", &g).unwrap();
        assert!(t.retried && !t.last_problems.is_empty());
        assert_eq!(llm.requests().len(), 2);
        // A clean first answer is not retried.
        let llm = Scripted::new().text("The e-invoice.");
        let t = translate(&llm, "Hóa đơn điện tử.", &g).unwrap();
        assert!(!t.retried && t.last_problems.is_empty());
        assert_eq!(llm.requests().len(), 1);
    }
}
