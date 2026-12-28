//! Text helpers that understand Vietnamese.
//!
//! Customers often type without accents ("giao hang chieu mai"), so most matching works on a
//! *folded* form: accents removed, `đ` → `d`, lower case. Quotes from a source are checked on the
//! original text, accents included.

use std::collections::HashSet;
use std::hash::Hash;
use unicode_normalization::UnicodeNormalization;

/// Remove accents and lower-case: "Đơn hàng Số 5" → "don hang so 5".
pub fn fold(s: &str) -> String {
    s.nfd()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .map(|c| match c {
            'đ' | 'Đ' => 'd',
            other => other,
        })
        .collect::<String>()
        .to_lowercase()
}

/// Folded words: letters and digits only.
pub fn words(s: &str) -> Vec<String> {
    fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Character n-grams of the folded text, padded with spaces, for fuzzy matching.
pub fn char_ngrams(s: &str, n: usize) -> Vec<String> {
    let padded: Vec<char> = format!(" {} ", words(s).join(" ")).chars().collect();
    if padded.len() < n {
        return vec![padded.iter().collect()];
    }
    padded.windows(n).map(|w| w.iter().collect()).collect()
}

/// Canonical composed form, so "ệ" typed two ways compares equal.
pub fn nfc(s: &str) -> String {
    s.nfc().collect()
}

/// Edit distance in characters.
pub fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        curr[0] = i;
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            curr[j] = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

/// 1.0 for the same folded text, 0.0 for nothing in common.
pub fn similarity(a: &str, b: &str) -> f64 {
    let (a, b) = (fold(a), fold(b));
    let longest = a.chars().count().max(b.chars().count());
    if longest == 0 {
        return 1.0;
    }
    1.0 - levenshtein(&a, &b) as f64 / longest as f64
}

pub fn jaccard<T: Eq + Hash>(a: &HashSet<T>, b: &HashSet<T>) -> f64 {
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    a.intersection(b).count() as f64 / a.union(b).count() as f64
}

fn normalize_quote(s: &str) -> String {
    nfc(s)
        .replace(['“', '”'], "\"")
        .replace(['‘', '’'], "'")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// True when `quote` appears in `source` word for word (ignoring case and spacing).
pub fn contains_quote(source: &str, quote: &str) -> bool {
    let quote = normalize_quote(quote);
    !quote.is_empty() && normalize_quote(source).contains(&quote)
}

/// Split into sentences on . ! ? and line breaks, without breaking "1.250.000".
pub fn sentences(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut current = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c == '\n' {
            push_sentence(&mut out, &mut current);
            continue;
        }
        current.push(c);
        let next = chars.get(i + 1).copied();
        if matches!(c, '.' | '!' | '?') && next.is_none_or(char::is_whitespace) {
            push_sentence(&mut out, &mut current);
        }
    }
    push_sentence(&mut out, &mut current);
    out
}

fn push_sentence(out: &mut Vec<String>, current: &mut String) {
    let trimmed = current.trim();
    if !trimmed.is_empty() {
        out.push(trimmed.to_string());
    }
    current.clear();
}

/// Numbers written in text, reading both "1.250.000" and "1,250,000" as 1250000, and "1,5" and
/// "1.5" as 1.5. A separator followed by exactly three digits is a thousands separator.
pub fn numbers_in(s: &str) -> Vec<f64> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len()
            && (chars[i].is_ascii_digit()
                || ((chars[i] == '.' || chars[i] == ',')
                    && chars.get(i + 1).is_some_and(char::is_ascii_digit)))
        {
            i += 1;
        }
        let run: String = chars[start..i].iter().collect();
        if let Some(n) = parse_number(&run) {
            out.push(n);
        }
    }
    out
}

/// Parse one number written with Vietnamese or English separators.
pub fn parse_number(run: &str) -> Option<f64> {
    let groups: Vec<&str> = run.split(['.', ',']).collect();
    if groups.len() == 1 {
        return run.parse().ok();
    }
    let last = groups[groups.len() - 1];
    if last.len() == 3 {
        groups.concat().parse().ok()
    } else {
        let whole = groups[..groups.len() - 1].concat();
        format!("{whole}.{last}").parse().ok()
    }
}

/// "1.250.000 đ".
pub fn format_vnd(amount: i64) -> String {
    format!("{} đ", group_thousands(amount))
}

/// "1.250.000", as written in Vietnam and much of Europe.
pub fn group_thousands(n: i64) -> String {
    group(n, '.')
}

/// "1,250,000", as written in English.
pub fn commas(n: i64) -> String {
    group(n, ',')
}

/// "1,250.00" from an amount in cents.
pub fn cents(n: i64) -> String {
    let sign = if n < 0 { "-" } else { "" };
    let n = n.abs();
    format!("{sign}{}.{:02}", commas(n / 100), n % 100)
}

fn group(n: i64, separator: char) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(separator);
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_vietnamese() {
        assert_eq!(
            fold("Đơn hàng SỐ 5 giao chiều mai"),
            "don hang so 5 giao chieu mai"
        );
        assert_eq!(words("Nước suối, 500ml!"), vec!["nuoc", "suoi", "500ml"]);
        // Decomposed input folds the same way.
        assert_eq!(fold("Vie\u{0302}\u{0323}t"), "viet");
    }

    #[test]
    fn similarity_and_distance() {
        assert_eq!(levenshtein("kitten", "sitting"), 3);
        assert!(similarity("Nước suối Lavie", "nuoc suoi lavie") > 0.99);
        assert!(similarity("bia", "nước mắm") < 0.3);
    }

    #[test]
    fn quotes_must_be_word_for_word() {
        let source = "Công ty TNHH  Mẫu An Phát, mã số thuế 0000000001.";
        assert!(contains_quote(source, "công ty TNHH Mẫu An Phát"));
        assert!(!contains_quote(source, "Cong ty TNHH Mau An Phat"));
        assert!(!contains_quote(source, ""));
    }

    #[test]
    fn reads_numbers_in_both_conventions() {
        assert_eq!(
            numbers_in("Tổng 1.250.000 đ, giảm 2,5% còn 1,218,750"),
            vec![1_250_000.0, 2.5, 1_218_750.0]
        );
        assert_eq!(
            numbers_in("v1.5 on 2025-01-29"),
            vec![1.5, 2025.0, 1.0, 29.0]
        );
        assert_eq!(format_vnd(1_250_000), "1.250.000 đ");
        assert_eq!(group_thousands(-950), "-950");
        assert_eq!(commas(1_250_000), "1,250,000");
        assert_eq!(
            (cents(125_005), cents(-7)),
            ("1,250.05".into(), "-0.07".into())
        );
    }

    #[test]
    fn splits_sentences_but_not_amounts() {
        let s = sentences("Giá 1.250.000 đ. Giao ngày mai!\nCảm ơn");
        assert_eq!(s, vec!["Giá 1.250.000 đ.", "Giao ngày mai!", "Cảm ơn"]);
    }
}
