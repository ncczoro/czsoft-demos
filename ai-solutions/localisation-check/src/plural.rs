//! Which plural form a number takes, for 34 languages, after the rules of Unicode CLDR.
//!
//! English has two forms, Japanese one, Polish four, Arabic six. A translation that lacks one shows the
//! wrong word for some numbers, and nobody in the head office notices.

/// The parts of a number the rules look at, named as in CLDR.
#[derive(Clone, Copy, Debug)]
pub struct Number {
    /// The value.
    n: f64,
    /// Whole part.
    i: u64,
    /// Digits shown after the point, with (`v`) and as a number (`f`), and without trailing zeros (`t`).
    v: u32,
    f: u64,
    t: u64,
}

impl Number {
    /// Reads "1", "1.0" or "2.50"; the zeros matter in some languages.
    pub fn read(s: &str) -> Option<Self> {
        let (whole, part) = s.split_once('.').unwrap_or((s, ""));
        let trimmed = part.trim_end_matches('0');
        Some(Number {
            n: s.parse().ok()?,
            i: whole.parse().ok()?,
            v: part.len() as u32,
            f: if part.is_empty() {
                0
            } else {
                part.parse().ok()?
            },
            t: if trimmed.is_empty() {
                0
            } else {
                trimmed.parse().ok()?
            },
        })
    }

    /// The value modulo `m`, if it is a whole number; otherwise nothing fits.
    fn whole(&self, m: u64) -> Option<u64> {
        (self.n.fract() == 0.0).then(|| self.i % m)
    }
}

pub const LANGUAGES: [&str; 34] = [
    "ar", "bg", "cs", "cy", "da", "de", "el", "en", "es", "et", "fi", "fr", "ga", "he", "hi", "hr",
    "hu", "id", "it", "ja", "ko", "lt", "lv", "nl", "pl", "pt", "ro", "ru", "sk", "sl", "sv", "tr",
    "uk", "vi",
];

/// The forms a language needs for whole numbers, the last one for all others.
pub fn forms(language: &str) -> &'static [&'static str] {
    match language {
        "ja" | "ko" | "id" | "zh" | "th" => &["other"],
        "ar" => &["zero", "one", "two", "few", "many", "other"],
        "cy" => &["zero", "one", "two", "few", "many", "other"],
        "ga" => &["one", "two", "few", "many", "other"],
        "ru" | "uk" | "pl" => &["one", "few", "many"],
        "cs" | "sk" | "hr" | "ro" | "lt" => &["one", "few", "other"],
        "sl" => &["one", "two", "few", "other"],
        "lv" => &["zero", "one", "other"],
        "he" => &["one", "two", "other"],
        _ => &["one", "other"],
    }
}

/// The form for a number, or nothing for a language this table does not know.
pub fn form(language: &str, x: Number) -> Option<&'static str> {
    let Number { n, i, v, f, t } = x;
    let in_range =
        |m: u64, from: u64, to: u64| x.whole(m).is_some_and(|r| (from..=to).contains(&r));
    let million = |short: &'static str| {
        if n != 0.0 && v == 0 && i.is_multiple_of(1_000_000) {
            "many"
        } else {
            short
        }
    };
    Some(match language {
        "ja" | "ko" | "id" | "zh" | "th" => "other",
        "en" | "de" | "nl" | "sv" | "et" | "fi" => pick(&[(i == 1 && v == 0, "one")]),
        "bg" | "el" | "hu" | "tr" => pick(&[(n == 1.0, "one")]),
        "da" => pick(&[(n == 1.0 || (t != 0 && i <= 1), "one")]),
        "hi" | "vi" => pick(&[(i == 0 || n == 1.0, "one")]),
        "it" => million(pick(&[(i == 1 && v == 0, "one")])),
        "es" => million(pick(&[(n == 1.0, "one")])),
        "fr" | "pt" => million(pick(&[(i <= 1, "one")])),
        "ru" | "uk" => pick(&[
            (v == 0 && i % 10 == 1 && i % 100 != 11, "one"),
            (
                v == 0 && (2..=4).contains(&(i % 10)) && !(12..=14).contains(&(i % 100)),
                "few",
            ),
            (v == 0, "many"),
        ]),
        "pl" => pick(&[
            (i == 1 && v == 0, "one"),
            (
                v == 0 && (2..=4).contains(&(i % 10)) && !(12..=14).contains(&(i % 100)),
                "few",
            ),
            (v == 0, "many"),
        ]),
        "cs" | "sk" => pick(&[
            (i == 1 && v == 0, "one"),
            ((2..=4).contains(&i) && v == 0, "few"),
            (v != 0, "many"),
        ]),
        "hr" => {
            let one = |k: u64| k % 10 == 1 && k % 100 != 11;
            let few = |k: u64| (2..=4).contains(&(k % 10)) && !(12..=14).contains(&(k % 100));
            pick(&[
                ((v == 0 && one(i)) || one(f), "one"),
                ((v == 0 && few(i)) || few(f), "few"),
            ])
        }
        "sl" => pick(&[
            (v == 0 && i % 100 == 1, "one"),
            (v == 0 && i % 100 == 2, "two"),
            ((v == 0 && (3..=4).contains(&(i % 100))) || v != 0, "few"),
        ]),
        "ro" => pick(&[
            (i == 1 && v == 0, "one"),
            (
                v != 0 || n == 0.0 || (n != 1.0 && in_range(100, 1, 19)),
                "few",
            ),
        ]),
        "lt" => pick(&[
            (in_range(10, 1, 1) && !in_range(100, 11, 19), "one"),
            (in_range(10, 2, 9) && !in_range(100, 11, 19), "few"),
            (f != 0, "many"),
        ]),
        "lv" => pick(&[
            (
                in_range(10, 0, 0)
                    || in_range(100, 11, 19)
                    || (v == 2 && (11..=19).contains(&(f % 100))),
                "zero",
            ),
            (
                (in_range(10, 1, 1) && !in_range(100, 11, 11))
                    || (v == 2 && f % 10 == 1 && f % 100 != 11)
                    || (v != 2 && f % 10 == 1),
                "one",
            ),
        ]),
        "he" => pick(&[
            ((i == 1 && v == 0) || (i == 0 && v != 0), "one"),
            (i == 2 && v == 0, "two"),
        ]),
        "ga" => pick(&[
            (n == 1.0, "one"),
            (n == 2.0, "two"),
            (n.fract() == 0.0 && (3..=6).contains(&i), "few"),
            (n.fract() == 0.0 && (7..=10).contains(&i), "many"),
        ]),
        "cy" => pick(&[
            (n == 0.0, "zero"),
            (n == 1.0, "one"),
            (n == 2.0, "two"),
            (n == 3.0, "few"),
            (n == 6.0, "many"),
        ]),
        "ar" => pick(&[
            (n == 0.0, "zero"),
            (n == 1.0, "one"),
            (n == 2.0, "two"),
            (in_range(100, 3, 10), "few"),
            (in_range(100, 11, 99), "many"),
        ]),
        _ => return None,
    })
}

fn pick(rules: &[(bool, &'static str)]) -> &'static str {
    rules
        .iter()
        .find(|(fits, _)| *fits)
        .map_or("other", |(_, f)| f)
}

/// Reads the examples in a CLDR file: "0, 2~16, 100, 1000, …" or "0.0~1.5, 10.0".
pub fn examples(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in text.split(',').map(str::trim) {
        // Compact numbers such as 1c6 stand for "1 million" in writing; this demo leaves them out.
        if part.is_empty() || part == "…" || part.contains(['c', 'e']) {
            continue;
        }
        match part.split_once('~') {
            None => out.push(part.to_string()),
            Some((a, b)) => {
                let places = a.split_once('.').map_or(0, |(_, d)| d.len());
                let step = 10f64.powi(places as i32);
                let (Ok(from), Ok(to)) = (a.parse::<f64>(), b.parse::<f64>()) else {
                    continue;
                };
                for k in (from * step).round() as i64..=(to * step).round() as i64 {
                    out.push(format!("{:.places$}", k as f64 / step));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_get_the_form_their_language_uses() {
        let f = |l: &str, n: &str| form(l, Number::read(n).unwrap()).unwrap();
        assert_eq!(
            [f("en", "1"), f("en", "1.0"), f("fr", "0"), f("fr", "1.5")],
            ["one", "other", "one", "one"]
        );
        assert_eq!(
            [
                f("pl", "1"),
                f("pl", "3"),
                f("pl", "5"),
                f("pl", "12"),
                f("pl", "22")
            ],
            ["one", "few", "many", "many", "few"]
        );
        assert_eq!(
            [
                f("ar", "0"),
                f("ar", "2"),
                f("ar", "103"),
                f("ar", "111"),
                f("ar", "100")
            ],
            ["zero", "two", "few", "many", "other"]
        );
        assert_eq!(
            [f("ja", "1"), f("sl", "102"), f("lt", "21"), f("cy", "6")],
            ["other", "two", "one", "many"]
        );
    }

    #[test]
    fn every_language_uses_exactly_its_forms_for_whole_numbers() {
        for l in LANGUAGES {
            let mut used: Vec<&str> = (0..2_000)
                .filter_map(|n| form(l, Number::read(&n.to_string()).unwrap()))
                .collect();
            used.sort_unstable();
            used.dedup();
            let mut expected = forms(l).to_vec();
            expected.sort_unstable();
            assert_eq!(used, expected, "{l}");
        }
    }

    #[test]
    fn example_lists_are_unfolded() {
        assert_eq!(examples("0, 2~4, 100, 1c6, …"), ["0", "2", "3", "4", "100"]);
        assert_eq!(examples("0.0~0.2, 1.50"), ["0.0", "0.1", "0.2", "1.50"]);
    }
}
