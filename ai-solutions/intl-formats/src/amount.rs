//! Amounts of money, with the marks for thousands and decimals of many countries.

use crate::{Country, Reading, plain};

#[derive(Clone, Debug, PartialEq)]
pub struct Money {
    pub value: f64,
    pub currency: Option<String>,
}

/// Signs and codes, longest first. A sign with several currencies is decided by the country.
const SIGNS: [(&str, &[&str]); 25] = [
    ("R$", &["BRL"]),
    ("US$", &["USD"]),
    ("A$", &["AUD"]),
    ("CA$", &["CAD"]),
    ("Kč", &["CZK"]),
    ("CHF", &["CHF"]),
    ("Ft", &["HUF"]),
    ("zł", &["PLN"]),
    ("kr.", &["DKK", "NOK", "SEK"]),
    ("kr", &["SEK", "NOK", "DKK"]),
    ("€", &["EUR"]),
    ("£", &["GBP"]),
    ("₹", &["INR"]),
    ("₫", &["VND"]),
    ("đ", &["VND"]),
    ("₩", &["KRW"]),
    ("₺", &["TRY"]),
    ("元", &["CNY"]),
    ("円", &["JPY"]),
    ("원", &["KRW"]),
    ("￥", &["JPY", "CNY"]),
    ("¥", &["JPY", "CNY"]),
    ("$", &["USD", "CAD", "AUD"]),
    ("Rs", &["INR"]),
    ("CN¥", &["CNY"]),
];

const CODES: [&str; 20] = [
    "USD", "EUR", "GBP", "JPY", "CNY", "KRW", "VND", "INR", "BRL", "PLN", "CZK", "HUF", "SEK",
    "NOK", "DKK", "TRY", "AUD", "CAD", "CHF", "SGD",
];

/// Currencies without cents: a mark in front of three digits can only stand for thousands.
fn whole(currency: &str) -> bool {
    matches!(currency, "JPY" | "KRW" | "VND")
}

/// Values a number can have, given the mark before decimals if it is known.
fn values(digits: &str, decimal: Option<char>, no_cents: bool) -> Vec<f64> {
    let marks: Vec<char> = digits.chars().filter(|c| !c.is_ascii_digit()).collect();
    let number = |thousands: &[char], point: Option<char>| -> Option<f64> {
        let (front, back) = match point {
            Some(p) => digits.rsplit_once(p)?,
            None => (digits, ""),
        };
        if back.contains(|c: char| !c.is_ascii_digit()) || (point.is_some() && back.is_empty()) {
            return None;
        }
        let groups: Vec<&str> = front.split(|c| thousands.contains(&c)).collect();
        // 1.234.567 and the Indian 12,34,567. Anything else is no number: 12.34.56 may be a date.
        let last = groups.len() - 1;
        let fine = groups.iter().enumerate().all(|(i, g)| {
            let digits = !g.is_empty() && g.bytes().all(|b| b.is_ascii_digit());
            let indian = thousands == [','] && groups.len() > 2 && g.len() == 2;
            digits
                && (last == 0
                    || (i == 0 && g.len() <= 3)
                    || (i > 0 && g.len() == 3)
                    || (i < last && indian))
        });
        fine.then(|| format!("{}.{}0", groups.concat(), back).parse().ok())
            .flatten()
    };
    let mut kinds = marks.clone();
    kinds.dedup();
    match kinds.as_slice() {
        [] => number(&[], None).into_iter().collect(),
        // Two kinds of marks: the last one stands before the decimals.
        [.., t, d] if *d != ' ' && *d != '\'' => {
            if kinds.len() == 2 && marks.iter().filter(|m| *m == d).count() == 1 {
                number(&[*t], Some(*d)).into_iter().collect()
            } else {
                vec![]
            }
        }
        [d] if marks.len() > 1 || matches!(d, ' ' | '\'') => {
            number(&[*d], None).into_iter().collect()
        }
        [d] => {
            let after = digits.len() - digits.find(*d).unwrap_or(0) - 1;
            let as_decimal = number(&[], Some(*d));
            let as_thousand = if after == 3 {
                number(&[*d], None).filter(|_| !digits.starts_with('0'))
            } else {
                None
            };
            match (as_thousand, as_decimal) {
                (Some(t), _) if no_cents => vec![t],
                (Some(t), Some(x)) => match decimal {
                    Some(m) if m == *d => vec![x],
                    Some(_) => vec![t],
                    None => vec![t, x],
                },
                (t, x) => t.or(x).into_iter().collect(),
            }
        }
        _ => vec![],
    }
}

pub fn read(text: &str, country: Option<&Country>) -> Reading<Money> {
    let mut s = plain(text);
    let mut negative = false;
    if s.starts_with('(') && s.contains(')') {
        negative = true;
        s = s.replace(['(', ')'], "");
    }
    let mut currencies: Vec<&str> = Vec::new();
    if let Some(code) = CODES.iter().find(|c| s.contains(*c)) {
        currencies = vec![code];
        s = s.replace(code, " ");
    } else {
        let mut signs = SIGNS.to_vec();
        signs.sort_by_key(|(s, _)| std::cmp::Reverse(s.len()));
        if let Some((sign, list)) = signs.iter().find(|(x, _)| s.contains(x)) {
            currencies = list.to_vec();
            s = s.replace(sign, " ");
        }
    }
    // The country picks among currencies that share a sign, and only among those.
    if let Some(c) = country
        && currencies.contains(&c.currency)
    {
        currencies = vec![c.currency];
    }
    let mut s = s.trim();
    for sign in ['-', '+'] {
        if s.starts_with(sign) || s.ends_with(sign) {
            negative |= sign == '-';
            s = s.trim_matches(sign).trim();
        }
    }
    let ok = !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | ' ' | '\''))
        && s.starts_with(|c: char| c.is_ascii_digit());
    if !ok {
        return Reading::None;
    }
    let decimal = country.map(|c| c.decimal);
    let options: Vec<Option<&str>> = if currencies.is_empty() {
        vec![None]
    } else {
        currencies.iter().map(|c| Some(*c)).collect()
    };
    let mut all = Vec::new();
    for c in options {
        for v in values(s, decimal, c.is_some_and(whole)) {
            all.push(Money {
                value: if negative { -v } else { v },
                currency: c.map(Into::into),
            });
        }
    }
    Reading::from(all)
}
