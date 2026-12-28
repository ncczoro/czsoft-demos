//! Dates in digits, with month names in fifteen languages, and in the East Asian form.

use crate::Order::{DayMonthYear, MonthDayYear, YearMonthDay};
use crate::{Country, Order, Reading, plain};
use czai::date::Date;
use czai::text::fold;

/// Month names in 15 languages and the Austrian ones; the first letters are enough as long as they fit one month only.
const MONTHS: [[&str; 12]; 16] = [
    [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ],
    [
        "januar",
        "februar",
        "marz",
        "april",
        "mai",
        "juni",
        "juli",
        "august",
        "september",
        "oktober",
        "november",
        "dezember",
    ],
    [
        "janvier",
        "fevrier",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "aout",
        "septembre",
        "octobre",
        "novembre",
        "decembre",
    ],
    [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],
    [
        "gennaio",
        "febbraio",
        "marzo",
        "aprile",
        "maggio",
        "giugno",
        "luglio",
        "agosto",
        "settembre",
        "ottobre",
        "novembre",
        "dicembre",
    ],
    [
        "janeiro",
        "fevereiro",
        "marco",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ],
    [
        "januari",
        "februari",
        "maart",
        "april",
        "mei",
        "juni",
        "juli",
        "augustus",
        "september",
        "oktober",
        "november",
        "december",
    ],
    [
        "stycznia",
        "lutego",
        "marca",
        "kwietnia",
        "maja",
        "czerwca",
        "lipca",
        "sierpnia",
        "wrzesnia",
        "pazdziernika",
        "listopada",
        "grudnia",
    ],
    [
        "ledna",
        "unora",
        "brezna",
        "dubna",
        "kvetna",
        "cervna",
        "cervence",
        "srpna",
        "zari",
        "rijna",
        "listopadu",
        "prosince",
    ],
    [
        "tammikuuta",
        "helmikuuta",
        "maaliskuuta",
        "huhtikuuta",
        "toukokuuta",
        "kesakuuta",
        "heinakuuta",
        "elokuuta",
        "syyskuuta",
        "lokakuuta",
        "marraskuuta",
        "joulukuuta",
    ],
    [
        "januar",
        "februar",
        "marcius",
        "aprilis",
        "majus",
        "junius",
        "julius",
        "augusztus",
        "szeptember",
        "oktober",
        "november",
        "december",
    ],
    [
        "ocak", "subat", "mart", "nisan", "mayis", "haziran", "temmuz", "agustos", "eylul", "ekim",
        "kasim", "aralik",
    ],
    [
        "januari",
        "februari",
        "mars",
        "april",
        "maj",
        "juni",
        "juli",
        "augusti",
        "september",
        "oktober",
        "november",
        "december",
    ],
    [
        "januar",
        "februar",
        "marts",
        "april",
        "maj",
        "juni",
        "juli",
        "august",
        "september",
        "oktober",
        "november",
        "december",
    ],
    [
        "januar",
        "februar",
        "mars",
        "april",
        "mai",
        "juni",
        "juli",
        "august",
        "september",
        "oktober",
        "november",
        "desember",
    ],
    [
        "janner",
        "feber",
        "marz",
        "april",
        "mai",
        "juni",
        "juli",
        "august",
        "september",
        "oktober",
        "november",
        "dezember",
    ],
];

/// Short forms that are not simply the first letters.
const SHORT: [(&str, u32); 15] = [
    // March nearly everywhere, although the Finnish November begins with these letters too.
    ("mar", 3),
    ("sty", 1),
    ("lut", 2),
    ("mrt", 3),
    ("kwi", 4),
    ("cze", 6),
    ("lip", 7),
    ("sie", 8),
    ("wrz", 9),
    ("paz", 10),
    ("lis", 11),
    ("gru", 12),
    ("sept", 9),
    ("juil", 7),
    ("maj", 5),
];

fn months(word: &str) -> Vec<u32> {
    // Turkish has an i without a dot, which folding leaves alone.
    let w = fold(word)
        .replace('ı', "i")
        .trim_end_matches('.')
        .to_string();
    if let Some((_, m)) = SHORT.iter().find(|(s, _)| *s == w) {
        return vec![*m];
    }
    if w.len() < 3 {
        return vec![];
    }
    let exact: Vec<u32> = MONTHS
        .iter()
        .flat_map(|l| (1..).zip(l))
        .filter(|(_, n)| **n == w)
        .map(|(m, _)| m)
        .collect();
    let mut out = if exact.is_empty() {
        MONTHS
            .iter()
            .flat_map(|l| (1..).zip(l))
            .filter(|(_, n)| n.starts_with(&w))
            .map(|(m, _)| m)
            .collect()
    } else {
        exact
    };
    out.sort_unstable();
    out.dedup();
    out
}

/// 26 is 2026, 87 is 1987: at most ten years ahead.
fn year(n: u32, digits: usize) -> Option<i32> {
    match digits {
        4 => Some(n as i32),
        2 => Some(if n <= 36 {
            2000 + n as i32
        } else {
            1900 + n as i32
        }),
        _ => None,
    }
}

pub fn read(text: &str, country: Option<&Country>) -> Reading<Date> {
    let s = plain(text);
    // 2026年4月3日, 2026년 4월 3일, 令和8年4月3日
    if s.contains(['年', '년']) {
        let era = [("令和", 2018), ("平成", 1988), ("昭和", 1925)]
            .iter()
            .find(|(e, _)| s.contains(e))
            .map_or(0, |(_, y)| *y);
        let n: Vec<u32> = s
            .replace("元年", "1年")
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|p| p.parse().ok())
            .collect();
        return match n.as_slice() {
            [y, m, d] => Reading::from(Date::new(*y as i32 + era, *m, *d).into_iter().collect()),
            _ => Reading::None,
        };
    }
    // Numbers and words, in order. Words that are no month (weekdays, "de", "ngày") are left out.
    let mut numbers: Vec<(u32, usize)> = Vec::new();
    let mut names: Vec<(usize, Vec<u32>)> = Vec::new();
    for part in s
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
    {
        let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
        if !digits.is_empty() {
            // "3rd", "1er", "3º"
            if part.len() - digits.len() > 3 || digits.len() > 4 {
                return Reading::None;
            }
            numbers.push((digits.parse().unwrap_or(0), digits.len()));
        } else {
            let m = months(part);
            if !m.is_empty() {
                names.push((numbers.len(), m));
            }
        }
    }
    let make = |y: (u32, usize), m: u32, d: u32| year(y.0, y.1).and_then(|y| Date::new(y, m, d));
    // A weekday such as "Mar" (Tuesday in Spanish) can look like a month: any month word may be the one.
    if let [a, b] = numbers.as_slice() {
        let mut all = Vec::new();
        for m in names.iter().flat_map(|(_, m)| m) {
            if a.1 == 4 {
                all.extend(make(*a, *m, b.0));
            } else if b.1 == 4 || b.1 == 2 {
                all.extend(make(*b, *m, a.0));
            }
        }
        return Reading::from(all);
    }
    let [a, b, c] = numbers.as_slice() else {
        return Reading::None;
    };
    if !names.is_empty() {
        return Reading::None;
    }
    if a.1 == 4 {
        return Reading::from(make(*a, b.0, c.0).into_iter().collect());
    }
    let try_order = |o: Order| match o {
        DayMonthYear => make(*c, b.0, a.0),
        MonthDayYear => make(*c, a.0, b.0),
        YearMonthDay => (a.1 == 2).then(|| make(*a, b.0, c.0)).flatten(),
    };
    // The country's order comes first. If that is no date, the text was written elsewhere.
    if let Some(d) = country.and_then(|c| try_order(c.order)) {
        return Reading::One(d);
    }
    // Dots stand between the parts nearly everywhere but in countries that begin with the month.
    let dots = s.contains('.') && !s.contains('/');
    let orders: &[Order] = if dots {
        &[DayMonthYear]
    } else {
        &[DayMonthYear, MonthDayYear]
    };
    let mut all: Vec<Date> = orders.iter().filter_map(|o| try_order(*o)).collect();
    if c.1 == 2 && country.is_none() {
        all.extend(try_order(YearMonthDay));
    }
    Reading::from(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_names_in_many_languages() {
        let d = Reading::One(Date::new(2026, 4, 3).unwrap());
        for t in [
            "3 April 2026",
            "April 3, 2026",
            "3. April 2026",
            "3 avril 2026",
            "3 de abril de 2026",
            "3 kwietnia 2026",
            "3 kwi 2026",
            "2026. április 3.",
            "3 Nisan 2026",
            "3.4.2026 ",
            "Fri, 3rd Apr 2026",
            "2026年4月3日",
            "2026년 4월 3일",
            "令和8年4月3日",
            "ngày 3 tháng 4 năm 2026",
            "٣ April ٢٠٢٦",
        ] {
            if t.starts_with("ngày") {
                // Digits with words between them: day, month and year as in Vietnamese.
                assert_eq!(read(t, crate::country("VN")), d, "{t}");
            } else {
                assert_eq!(read(t, None), d, "{t}");
            }
        }
        assert_eq!(read("1 листопада", None), Reading::None);
    }

    #[test]
    fn short_years_are_asked_about() {
        assert!(matches!(read("03-04-05", None), Reading::Ask(v) if v.len() == 3));
        assert_eq!(
            read("26-04-03", crate::country("SE")),
            Reading::One(Date::new(2026, 4, 3).unwrap())
        );
    }
}
