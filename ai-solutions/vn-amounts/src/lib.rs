//! Vietnamese amounts: reading "2tr5", "500k", "1 tỷ 2", "hai triệu rưỡi", and writing amounts in
//! words for invoices (AI solution 48).
//!
//! Prices in chat are written the way people say them, and every invoice must also show the total
//! in words. Reading the first wrong loses an order; writing the second wrong makes an invoice
//! that has to be cancelled and reissued. Both are rules, so this is code, not a model.

use czai::ml::Rng;
use czai::text::{fold, parse_number};

const DIGITS: [&str; 10] = [
    "không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín",
];

/// Words for one group of three digits. `inner` groups (after a higher group) read their
/// hundreds and "linh" in full: 1.000.050 is "một triệu không trăm năm mươi".
fn group_words(n: u64, inner: bool, out: &mut Vec<&'static str>) {
    let (h, t, u) = (
        (n / 100) as usize,
        (n / 10 % 10) as usize,
        (n % 10) as usize,
    );
    if inner || h > 0 {
        out.push(DIGITS[h]);
        out.push("trăm");
    }
    match t {
        0 if u > 0 && (inner || h > 0) => out.push("linh"),
        0 => {}
        1 => out.push("mười"),
        _ => {
            out.push(DIGITS[t]);
            out.push("mươi");
        }
    }
    match u {
        0 => {}
        1 if t >= 2 => out.push("mốt"),
        5 if t >= 1 => out.push("lăm"),
        _ => out.push(DIGITS[u]),
    }
}

/// "Mười hai triệu sáu trăm năm mươi nghìn đồng".
pub fn in_words(amount: u64) -> String {
    if amount == 0 {
        return "Không đồng".into();
    }
    // Groups of three digits from the right: units, nghìn, triệu, tỷ, nghìn tỷ, triệu tỷ, tỷ tỷ.
    const SCALES: [&str; 7] = ["", "nghìn", "triệu", "tỷ", "nghìn tỷ", "triệu tỷ", "tỷ tỷ"];
    let mut groups = Vec::new();
    let mut n = amount;
    while n > 0 {
        groups.push(n % 1000);
        n /= 1000;
    }
    let mut words: Vec<&str> = Vec::new();
    let top = groups.len() - 1;
    for i in (0..groups.len()).rev() {
        if groups[i] == 0 {
            continue;
        }
        group_words(groups[i], i < top, &mut words);
        if !SCALES[i].is_empty() {
            words.push(SCALES[i]);
        }
    }
    let text = words.join(" ");
    let mut c = text.chars();
    let first = c
        .next()
        .map(|f| f.to_uppercase().collect::<String>())
        .unwrap_or_default();
    format!("{first}{} đồng", c.as_str())
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    /// Digits with separators, and how many digits they have (for "2tr5" = 2,5 triệu).
    Num(f64, usize),
    /// A word, folded: lower case, no accents.
    Word(String),
    /// A scale, after merging "nghìn tỷ" into 10^12.
    Scale(f64),
    Other,
}

fn tokens(text: &str) -> Vec<Tok> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || (matches!(chars[i], '.' | ',')
                        && chars.get(i + 1).is_some_and(char::is_ascii_digit)))
            {
                i += 1;
            }
            let run: String = chars[start..i].iter().collect();
            let digits = run.chars().filter(char::is_ascii_digit).count();
            match parse_number(&run) {
                Some(v) => out.push(Tok::Num(v, digits)),
                None => out.push(Tok::Other),
            }
        } else if c.is_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_alphabetic() {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            out.push(Tok::Word(fold(&word)));
        } else {
            if !c.is_whitespace() {
                out.push(Tok::Other);
            }
            i += 1;
        }
    }
    out
}

/// Scale words, folded, with their value. "củ", "lít" and "tỏi" are slang for a million, a
/// hundred thousand and a billion.
fn scale(word: &str) -> Option<f64> {
    Some(match word {
        "k" | "nghin" | "ngan" => 1e3,
        "lit" => 1e5,
        "tr" | "trieu" | "cu" => 1e6,
        "ty" | "ti" | "toi" => 1e9,
        _ => return None,
    })
}

fn digit_word(word: &str) -> Option<f64> {
    Some(match word {
        "khong" => 0.0,
        "mot" => 1.0,
        "hai" => 2.0,
        "ba" => 3.0,
        "bon" | "tu" => 4.0,
        "nam" | "lam" | "nham" => 5.0,
        "sau" => 6.0,
        "bay" => 7.0,
        "tam" => 8.0,
        "chin" => 9.0,
        _ => return None,
    })
}

fn is_number_part(t: &Tok) -> bool {
    match t {
        Tok::Num(..) => true,
        Tok::Word(w) => {
            digit_word(w).is_some()
                || scale(w).is_some()
                || matches!(
                    w.as_str(),
                    "muoi" | "tram" | "chuc" | "linh" | "le" | "ruoi" | "dong" | "vnd" | "d"
                )
        }
        Tok::Scale(_) => true,
        Tok::Other => false,
    }
}

/// Value below a thousand from words and digits: "hai trăm linh năm", "mười lăm", "500".
fn small(toks: &[Tok]) -> Option<f64> {
    let mut value = 0.0;
    let mut pending: Option<f64> = None;
    let mut seen = false;
    for t in toks {
        match t {
            Tok::Num(v, _) => {
                pending = Some(pending.unwrap_or(0.0) + v);
                seen = true;
            }
            Tok::Word(w) => match w.as_str() {
                "tram" => {
                    value += pending.take().unwrap_or(1.0) * 100.0;
                    seen = true;
                }
                "chuc" => {
                    value += pending.take().unwrap_or(1.0) * 10.0;
                    seen = true;
                }
                // "mươi" after a digit multiplies it; "mười" (folded the same) is ten.
                "muoi" => {
                    value += match pending.take() {
                        Some(d) => d * 10.0,
                        None => 10.0,
                    };
                    seen = true;
                }
                "linh" | "le" | "dong" | "vnd" | "d" => {}
                "ruoi" => value += 50.0 * f64::from(u8::from(value >= 100.0)),
                w => {
                    let d = digit_word(w)?;
                    // "hai mươi lăm": the digit after the tens adds; "mốt" folds to "mot".
                    pending = Some(pending.unwrap_or(0.0) + d);
                    seen = true;
                }
            },
            Tok::Scale(_) | Tok::Other => return None,
        }
    }
    seen.then(|| value + pending.unwrap_or(0.0))
}

fn is_currency(t: &Tok) -> bool {
    matches!(t, Tok::Word(w) if matches!(w.as_str(), "dong" | "vnd" | "d"))
}

fn value_of(toks: &[Tok]) -> Option<f64> {
    // Drop currency words, and merge "nghìn tỷ", "triệu tỷ", "tỷ tỷ" into one scale.
    let mut merged: Vec<Tok> = Vec::new();
    for t in toks.iter().filter(|t| !is_currency(t)) {
        let s = match t {
            Tok::Word(w) => scale(w),
            Tok::Scale(s) => Some(*s),
            _ => None,
        };
        match (s, merged.last_mut()) {
            (Some(s), Some(Tok::Scale(prev))) if s >= 1e9 => *prev *= s,
            (Some(s), _) => merged.push(Tok::Scale(s)),
            (None, _) => merged.push(t.clone()),
        }
    }
    let toks = merged.as_slice();
    if toks.is_empty() {
        return None;
    }
    // Split at the largest scale.
    let mut best: Option<(usize, f64)> = None;
    for (i, t) in toks.iter().enumerate() {
        if let Tok::Scale(s) = t
            && best.is_none_or(|(_, b)| *s > b)
        {
            best = Some((i, *s));
        }
    }
    let Some((i, s)) = best else {
        return small(toks);
    };
    let left = &toks[..i];
    let right = &toks[i + 1..];
    let left_value = if left.is_empty() {
        1.0
    } else {
        value_of(left)?
    };
    let right_value = match right {
        [] => 0.0,
        // "2tr5" and "1 tỷ 250": leading digits of the next unit down.
        [Tok::Num(v, digits)] => v * s / 10f64.powi(*digits as i32),
        // "1 tỷ 2" in words: "một tỷ hai".
        [Tok::Word(w)] if digit_word(w).is_some() && w != "khong" => {
            digit_word(w).unwrap_or(0.0) * s / 10.0
        }
        [Tok::Word(w)] if w == "ruoi" => s / 2.0,
        _ => value_of(right)?,
    };
    Some(left_value * s + right_value)
}

/// An amount found in text: its value in đồng and the words it was written with.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub value: u64,
    pub text: String,
}

/// Amounts in free text. A run counts as money when it has a scale word (k, nghìn, triệu, tỷ…) or
/// a currency word (đ, đồng, VNĐ), or is a number with thousands separators: "30%", "2 cái" and
/// "15/12" are not money. A run written in digits ("2tr5") takes no number words, so "500k một
/// cái" is 500.000, not 500.100; a run in words ("hai triệu rưỡi") takes no digits.
pub fn amounts_in(text: &str) -> Vec<Found> {
    let toks = tokens(text);
    let mut out = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        let digits_mode = match &toks[i] {
            Tok::Num(..) => true,
            Tok::Word(w)
                if digit_word(w).is_some() || matches!(w.as_str(), "muoi" | "tram" | "chuc") =>
            {
                false
            }
            _ => {
                i += 1;
                continue;
            }
        };
        let start = i;
        i += 1;
        while i < toks.len() {
            let fits = match &toks[i] {
                Tok::Num(..) => digits_mode,
                Tok::Word(w) => {
                    scale(w).is_some()
                        || is_currency(&toks[i])
                        || w == "ruoi"
                        || (!digits_mode && is_number_part(&toks[i]))
                }
                Tok::Scale(_) | Tok::Other => false,
            };
            if !fits {
                break;
            }
            i += 1;
        }
        let run = &toks[start..i];
        let followed_by_symbol = toks.get(i).is_some_and(|t| *t == Tok::Other);
        let has_scale = run
            .iter()
            .any(|t| matches!(t, Tok::Word(w) if scale(w).is_some()));
        let has_currency = run.iter().any(is_currency);
        let separated = run
            .iter()
            .any(|t| matches!(t, Tok::Num(v, d) if *d >= 4 && *v >= 1000.0 && v.fract() == 0.0));
        if !(has_scale || has_currency || (separated && !followed_by_symbol)) {
            continue;
        }
        if let Some(v) = value_of(run)
            && v >= 1.0
        {
            out.push(Found {
                value: v.round() as u64,
                text: describe(run),
            });
        }
    }
    out
}

fn describe(toks: &[Tok]) -> String {
    toks.iter()
        .map(|t| match t {
            Tok::Num(v, _) => format!("{v}"),
            Tok::Word(w) => w.clone(),
            Tok::Scale(s) => format!("×{s}"),
            Tok::Other => "?".into(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Read an amount written in words, as on the "Bằng chữ" line of an invoice. Every word must be
/// part of the number; "đồng", "chẵn" and punctuation are allowed.
pub fn read_words(text: &str) -> Result<u64, String> {
    let mut toks = Vec::new();
    for t in tokens(text) {
        match &t {
            Tok::Word(w) if matches!(w.as_str(), "chan" | "bang" | "chu") => {}
            Tok::Word(w) if !is_number_part(&t) => {
                return Err(format!("\"{w}\" is not a number word"));
            }
            Tok::Other => {}
            _ => toks.push(t),
        }
    }
    value_of(&toks)
        .map(|v| v.round() as u64)
        .ok_or_else(|| "no amount in these words".into())
}

/// Does the amount in words match the amount in digits?
pub fn check_invoice(amount: u64, words: &str) -> Result<(), String> {
    match read_words(words) {
        Ok(v) if v == amount => Ok(()),
        Ok(v) => Err(format!(
            "the words say {}, the digits say {}",
            czai::text::group_thousands(v as i64),
            czai::text::group_thousands(amount as i64)
        )),
        Err(e) => Err(e),
    }
}

/// Hand-written chat messages with the amount they mean: `seen` were written before the parser
/// and used while writing it; the others were written after it and run once.
pub fn chat_cases(seen: bool) -> Vec<(String, u64)> {
    let text = if seen {
        include_str!("../data/chat.json")
    } else {
        include_str!("../data/chat_unseen.json")
    };
    let raw: serde_json::Value = serde_json::from_str(text).expect("chat cases");
    raw.as_array()
        .expect("array")
        .iter()
        .map(|c| {
            (
                c[0].as_str().unwrap_or("").to_string(),
                c[1].as_u64().unwrap_or(0),
            )
        })
        .collect()
}

/// Mistakes people make when typing an amount in words by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mistake {
    WrongDigitWord,
    MissingGroup,
    ScaleSwapped,
    DigitsTransposed,
}

impl Mistake {
    pub const ALL: [Mistake; 4] = [
        Mistake::WrongDigitWord,
        Mistake::MissingGroup,
        Mistake::ScaleSwapped,
        Mistake::DigitsTransposed,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Mistake::WrongDigitWord => "one digit word wrong (\"hai\" for \"ba\")",
            Mistake::MissingGroup => "a group left out (\"… triệu đồng\" without the nghìn part)",
            Mistake::ScaleSwapped => "nghìn and triệu swapped",
            Mistake::DigitsTransposed => "two digits of the amount swapped",
        }
    }
}

pub struct Invoice {
    pub amount: u64,
    pub words: String,
    pub mistake: Option<Mistake>,
}

/// Invoice totals: line items with 8% or 10% VAT, some with a planted mistake in the words or
/// the digits. Mistakes that happen to leave the value unchanged are not planted.
pub fn invoices(n: usize, seed: u64) -> Vec<Invoice> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    while out.len() < n {
        let lines = rng.range(1, 6);
        let mut net = 0u64;
        for _ in 0..lines {
            let price = rng.range(5, 5_000) as u64 * 1_000;
            net += price * rng.range(1, 20) as u64;
        }
        let vat = if rng.chance(0.5) { 8 } else { 10 };
        let amount = net + net * vat / 100;
        let words = in_words(amount);
        if !rng.chance(0.2) {
            out.push(Invoice {
                amount,
                words,
                mistake: None,
            });
            continue;
        }
        let mistake = *rng.pick(&Mistake::ALL);
        let changed = match mistake {
            Mistake::WrongDigitWord => {
                let parts: Vec<&str> = words.split(' ').collect();
                let spots: Vec<usize> = (0..parts.len())
                    .filter(|&i| DIGITS[1..].contains(&parts[i].to_lowercase().as_str()))
                    .collect();
                if spots.is_empty() {
                    continue;
                }
                let at = *rng.pick(&spots);
                let replacement = *rng.pick(&DIGITS[1..]);
                let mut p: Vec<String> = parts.iter().map(|s| s.to_string()).collect();
                p[at] = replacement.to_string();
                (amount, p.join(" "))
            }
            Mistake::MissingGroup => match words.find(" triệu ") {
                Some(i) if words.contains(" nghìn") => {
                    (amount, format!("{} triệu đồng", &words[..i]))
                }
                _ => continue,
            },
            Mistake::ScaleSwapped => {
                if !(words.contains("nghìn") && words.contains("triệu")) {
                    continue;
                }
                let w = words
                    .replace("triệu", "\u{0}")
                    .replace("nghìn", "triệu")
                    .replace('\u{0}', "nghìn");
                (amount, w)
            }
            Mistake::DigitsTransposed => {
                let mut d: Vec<char> = amount.to_string().chars().collect();
                if d.len() < 3 {
                    continue;
                }
                let at = rng.range(0, d.len() as i64 - 1) as usize;
                d.swap(at, at + 1);
                let wrong: u64 = d.iter().collect::<String>().parse().unwrap_or(amount);
                (wrong, words.clone())
            }
        };
        // Only keep mistakes that change what the words or digits say.
        if read_words(&changed.1).ok() == Some(changed.0) {
            continue;
        }
        out.push(Invoice {
            amount: changed.0,
            words: changed.1,
            mistake: Some(mistake),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_are_written_the_way_invoices_read_them() {
        let cases = [
            (0, "Không đồng"),
            (15, "Mười lăm đồng"),
            (21, "Hai mươi mốt đồng"),
            (25, "Hai mươi lăm đồng"),
            (105, "Một trăm linh năm đồng"),
            (111, "Một trăm mười một đồng"),
            (1_005, "Một nghìn không trăm linh năm đồng"),
            (1_000_050, "Một triệu không trăm năm mươi đồng"),
            (12_650_000, "Mười hai triệu sáu trăm năm mươi nghìn đồng"),
            (1_000_000_000, "Một tỷ đồng"),
            (2_000_500_000_000, "Hai nghìn tỷ năm trăm triệu đồng"),
            (
                1_234_567_891,
                "Một tỷ hai trăm ba mươi bốn triệu năm trăm sáu mươi bảy nghìn tám trăm chín mươi mốt đồng",
            ),
        ];
        for (n, words) in cases {
            assert_eq!(in_words(n), words, "{n}");
        }
    }

    #[test]
    fn words_read_back_to_the_same_amount() {
        let mut rng = Rng::new(1);
        for _ in 0..20_000 {
            let digits = rng.range(1, 16) as u32;
            let n = (rng.next_u64() % 10u64.pow(digits)).max(1);
            assert_eq!(read_words(&in_words(n)), Ok(n), "{n}: {}", in_words(n));
        }
        // Other ways people write the same words.
        assert_eq!(
            read_words("Một trăm lẻ năm nghìn đồng chẵn./."),
            Ok(105_000)
        );
        assert_eq!(read_words("hai mươi tư ngàn"), Ok(24_000));
        assert_eq!(read_words("Ba triệu hai trăm nghìn đồng"), Ok(3_200_000));
    }

    #[test]
    fn shorthand_in_chat_is_read() {
        let one = |t: &str| amounts_in(t).first().map(|f| f.value);
        assert_eq!(one("chuyển 2tr5 nha"), Some(2_500_000));
        assert_eq!(one("1 tỷ 2"), Some(1_200_000_000));
        assert_eq!(one("hai triệu rưỡi"), Some(2_500_000));
        assert_eq!(one("1.250.000đ"), Some(1_250_000));
        assert_eq!(one("cọc 2 củ"), Some(2_000_000));
        assert_eq!(one("gia 2 trieu ruoi"), Some(2_500_000));
        assert_eq!(one("trả trước 30%, còn 7tr"), Some(7_000_000));
        assert_eq!(one("ngày 15/12 giao 2 cái"), None);
    }

    #[test]
    fn invoice_words_that_disagree_with_the_digits_are_caught() {
        assert!(check_invoice(12_650_000, "Mười hai triệu sáu trăm năm mươi nghìn đồng").is_ok());
        let e = check_invoice(12_650_000, "Mười hai triệu sáu trăm nghìn đồng").unwrap_err();
        assert!(e.contains("12.600.000"), "{e}");
        assert!(check_invoice(5_000, "Năm nghìn đồng xin cảm ơn").is_err());
    }
}
