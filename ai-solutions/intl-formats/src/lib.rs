//! Reads dates and amounts as people in other countries write them, and asks when a text can mean two
//! things.
//!
//! 03/04/2026 is the third of April in Paris and the fourth of March in New York; 1.234 is a little more
//! than one or more than a thousand. A program that guesses is wrong in half of these cases without a
//! word. This one lists every reading and takes one only if the country, or the text itself, decides.

pub mod amount;
pub mod date;

/// What a text can mean.
#[derive(Clone, Debug, PartialEq)]
pub enum Reading<T> {
    One(T),
    /// More than one meaning: ask, with the possible answers.
    Ask(Vec<T>),
    None,
}

impl<T: PartialEq> Reading<T> {
    pub fn from(mut all: Vec<T>) -> Self {
        let mut one: Vec<T> = Vec::new();
        for x in all.drain(..) {
            if !one.contains(&x) {
                one.push(x);
            }
        }
        match one.len() {
            0 => Reading::None,
            1 => Reading::One(one.remove(0)),
            _ => Reading::Ask(one),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    DayMonthYear,
    MonthDayYear,
    YearMonthDay,
}

/// How a country writes. The mark before decimals and the marks between thousands.
#[derive(Clone, Copy, Debug)]
pub struct Country {
    pub code: &'static str,
    pub order: Order,
    pub decimal: char,
    pub currency: &'static str,
}

const fn c(code: &'static str, order: Order, decimal: char, currency: &'static str) -> Country {
    Country {
        code,
        order,
        decimal,
        currency,
    }
}

use Order::{DayMonthYear as Dmy, MonthDayYear as Mdy, YearMonthDay as Ymd};

pub const COUNTRIES: [Country; 26] = [
    c("US", Mdy, '.', "USD"),
    c("GB", Dmy, '.', "GBP"),
    c("IE", Dmy, '.', "EUR"),
    c("AU", Dmy, '.', "AUD"),
    c("IN", Dmy, '.', "INR"),
    c("DE", Dmy, ',', "EUR"),
    c("AT", Dmy, ',', "EUR"),
    c("CH", Dmy, '.', "CHF"),
    c("FR", Dmy, ',', "EUR"),
    c("ES", Dmy, ',', "EUR"),
    c("IT", Dmy, ',', "EUR"),
    c("PT", Dmy, ',', "EUR"),
    c("BR", Dmy, ',', "BRL"),
    c("NL", Dmy, ',', "EUR"),
    c("PL", Dmy, ',', "PLN"),
    c("CZ", Dmy, ',', "CZK"),
    c("SE", Ymd, ',', "SEK"),
    c("NO", Dmy, ',', "NOK"),
    c("DK", Dmy, ',', "DKK"),
    c("FI", Dmy, ',', "EUR"),
    c("HU", Ymd, ',', "HUF"),
    c("TR", Dmy, ',', "TRY"),
    c("JP", Ymd, '.', "JPY"),
    c("KR", Ymd, '.', "KRW"),
    c("CN", Ymd, '.', "CNY"),
    c("VN", Dmy, ',', "VND"),
];

pub fn country(code: &str) -> Option<&'static Country> {
    COUNTRIES.iter().find(|c| c.code == code)
}

/// Digits of other scripts and full-width ones become plain, odd blanks become ordinary.
pub fn plain(s: &str) -> String {
    s.chars()
        .filter_map(|c| {
            let u = c as u32;
            if let Some(z) = [0xff10, 0x660, 0x6f0, 0x966]
                .iter()
                .find(|z| (**z..**z + 10).contains(&u))
            {
                return char::from_digit(u - z, 10);
            }
            Some(match c {
                '\u{a0}' | '\u{202f}' | '\u{2009}' | '\u{3000}' | '\t' => ' ',
                '\u{2019}' => '\'',
                '\u{2212}' | '\u{2013}' => '-',
                '\u{200e}' | '\u{200f}' => return None,
                c => c,
            })
        })
        .collect::<String>()
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::amount::{Money, read as money};
    use crate::date::read as date;
    use czai::date::Date;

    #[test]
    fn the_same_text_means_different_days() {
        let d = |y, m, d| Date::new(y, m, d).unwrap();
        assert_eq!(
            date("03/04/2026", country("FR")),
            Reading::One(d(2026, 4, 3))
        );
        assert_eq!(
            date("03/04/2026", country("US")),
            Reading::One(d(2026, 3, 4))
        );
        assert_eq!(
            date("03/04/2026", None),
            Reading::Ask(vec![d(2026, 4, 3), d(2026, 3, 4)])
        );
        assert_eq!(date("13/04/2026", None), Reading::One(d(2026, 4, 13)));
        assert_eq!(date("04/04/2026", None), Reading::One(d(2026, 4, 4)));
        assert_eq!(date("31/02/2026", None), Reading::None);
    }

    #[test]
    fn a_country_never_overrules_the_text() {
        // An American file with a European date in it: the text decides.
        let d = Date::new(2026, 4, 23).unwrap();
        assert_eq!(date("23.04.2026", country("US")), Reading::One(d));
        assert_eq!(date("2026-04-23", country("US")), Reading::One(d));
    }

    #[test]
    fn amounts_are_read_or_asked_about() {
        let m = |value: f64, currency: &str| Money {
            value,
            currency: (!currency.is_empty()).then(|| currency.to_string()),
        };
        for (text, code, value, currency) in [
            ("1.234,56 €", None, 1234.56, "EUR"),
            ("$1,234.56", Some("US"), 1234.56, "USD"),
            ("1'234.50 CHF", None, 1234.5, "CHF"),
            ("12,34,567.00 ₹", None, 1_234_567.0, "INR"),
            ("1.234.567 ₫", None, 1_234_567.0, "VND"),
            ("25.000 ₫", None, 25_000.0, "VND"),
            ("¥1,234", Some("JP"), 1234.0, "JPY"),
            ("(1,250.00) USD", None, -1250.0, "USD"),
            ("1.234", Some("DE"), 1234.0, ""),
            ("1.234", Some("US"), 1.234, ""),
        ] {
            assert_eq!(
                money(text, code.and_then(country)),
                Reading::One(m(value, currency)),
                "{text}"
            );
        }
        assert_eq!(
            money("1.234 €", None),
            Reading::Ask(vec![m(1234.0, "EUR"), m(1.234, "EUR")])
        );
        assert!(matches!(money("¥1200", None), Reading::Ask(v) if v.len() == 2));
        assert_eq!(money("12,34,56 €", None), Reading::None);
    }
}
