//! Supplier invoices entered twice, found before they are paid twice.
//!
//! Accounting systems refuse the same invoice number for the same supplier record, so duplicates that
//! get through look different: the supplier exists twice in the master data ("Công ty TNHH Mẫu Phát"
//! and "CTY MAU PHAT"), the number is typed with or without its series and leading zeros, two digits
//! are swapped, or the amount was keyed with VAT the second time. Monthly invoices with the same
//! amount and consecutive numbers are not duplicates, and must not be flagged.

use czai::ml::Rng;
use czai::text;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Supplier {
    pub id: usize,
    pub name: String,
    pub tax_code: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub id: usize,
    pub supplier: usize,
    pub number: String,
    pub day: i64,
    pub amount: i64,
}

/// "Công ty TNHH Mẫu Phát" and "CTY MAU PHAT" → "mau phat".
pub fn name_key(name: &str) -> String {
    const LEGAL: [&str; 12] = [
        "cong", "ty", "cty", "tnhh", "cp", "co", "phan", "mtv", "dntn", "tm", "dv", "jsc",
    ];
    text::words(name)
        .into_iter()
        .filter(|w| !LEGAL.contains(&w.as_str()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The number part of an invoice number, with letters that look like digits read as digits.
/// "1C26TAA-0001234", "1234" and "0OO1234" → "1234".
pub fn number_key(number: &str) -> String {
    let compact: String = number
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_uppercase();
    // Keep what follows the series (letters then digits), if any.
    let tail =
        match compact.rfind(|c: char| c.is_ascii_alphabetic() && !matches!(c, 'O' | 'I' | 'L')) {
            Some(i) => &compact[i + 1..],
            None => &compact[..],
        };
    let digits: String = tail
        .chars()
        .map(|c| match c {
            'O' => '0',
            'I' | 'L' => '1',
            other => other,
        })
        .collect();
    digits.trim_start_matches('0').to_string()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NumberMatch {
    Same,
    /// Two neighbouring digits swapped, or one digit missing or extra.
    Typo,
    /// One digit different: a typo, or the next invoice in a monthly series.
    OneDigit,
    Different,
}

pub fn compare_numbers(a: &str, b: &str) -> NumberMatch {
    let (a, b) = (number_key(a), number_key(b));
    if a == b {
        return NumberMatch::Same;
    }
    let (x, y): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if x.len() == y.len() {
        let diff: Vec<usize> = (0..x.len()).filter(|&i| x[i] != y[i]).collect();
        if diff.len() == 2
            && diff[1] == diff[0] + 1
            && x[diff[0]] == y[diff[1]]
            && x[diff[1]] == y[diff[0]]
        {
            return NumberMatch::Typo;
        }
        if diff.len() == 1 {
            return NumberMatch::OneDigit;
        }
    } else if x.len().abs_diff(y.len()) == 1 && text::levenshtein(&a, &b) == 1 {
        return NumberMatch::Typo;
    }
    NumberMatch::Different
}

/// Amounts equal, or one is the other plus 8% or 10% VAT.
pub fn same_amount(a: i64, b: i64) -> bool {
    let (lo, hi) = (a.min(b) as f64, a.max(b) as f64);
    a == b || [1.08, 1.10].iter().any(|r| (hi - lo * r).abs() <= 1.0)
}

#[derive(Debug, Clone)]
pub struct Pair {
    pub first: usize,
    pub second: usize,
    pub reason: String,
}

/// Groups supplier records that are the same company: same tax code, or same name once legal words
/// are removed.
pub fn supplier_groups(suppliers: &[Supplier]) -> Vec<usize> {
    let mut parent: Vec<usize> = (0..suppliers.len()).collect();
    fn find(p: &mut [usize], i: usize) -> usize {
        let mut i = i;
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    let mut seen: HashMap<String, usize> = HashMap::new();
    for s in suppliers {
        let mut keys = vec![format!("name:{}", name_key(&s.name))];
        if let Some(t) = &s.tax_code {
            keys.push(format!("tax:{t}"));
        }
        for k in keys {
            if let Some(&other) = seen.get(&k) {
                let (a, b) = (find(&mut parent, s.id), find(&mut parent, other));
                parent[a] = b;
            } else {
                seen.insert(k, s.id);
            }
        }
    }
    (0..suppliers.len()).map(|i| find(&mut parent, i)).collect()
}

pub fn find_duplicates(suppliers: &[Supplier], entries: &[Entry]) -> Vec<Pair> {
    let group = supplier_groups(suppliers);
    let mut by_group: HashMap<usize, Vec<&Entry>> = HashMap::new();
    for e in entries {
        by_group.entry(group[e.supplier]).or_default().push(e);
    }
    let mut pairs = Vec::new();
    for list in by_group.values() {
        for (i, a) in list.iter().enumerate() {
            for b in &list[i + 1..] {
                let days = (a.day - b.day).abs();
                let amount = same_amount(a.amount, b.amount);
                let reason = match compare_numbers(&a.number, &b.number) {
                    NumberMatch::Same if a.supplier == b.supplier && a.number == b.number => None, // the system already refuses these
                    NumberMatch::Same => {
                        Some(format!("same invoice number ({} / {})", a.number, b.number))
                    }
                    NumberMatch::Typo if amount && days <= 45 => Some(format!(
                        "numbers differ by a typo ({} / {}), same amount",
                        a.number, b.number
                    )),
                    NumberMatch::OneDigit if amount && days <= 7 => Some(format!(
                        "numbers differ by one digit ({} / {}), same amount, {days} days apart",
                        a.number, b.number
                    )),
                    _ => None,
                };
                if let Some(mut reason) = reason {
                    if a.supplier != b.supplier {
                        reason.push_str("; supplier entered twice in the master data");
                    }
                    let (first, second) = if (a.day, a.id) <= (b.day, b.id) {
                        (a.id, b.id)
                    } else {
                        (b.id, a.id)
                    };
                    pairs.push(Pair {
                        first,
                        second,
                        reason,
                    });
                }
            }
        }
    }
    pairs.sort_by_key(|p| (p.first, p.second));
    pairs
}

/// What the accounting system checks: same supplier record and the same number, character for character.
pub fn system_check(entries: &[Entry]) -> Vec<(usize, usize)> {
    let mut seen: HashMap<(usize, String), usize> = HashMap::new();
    let mut out = Vec::new();
    for e in entries {
        if let Some(&first) = seen.get(&(e.supplier, e.number.clone())) {
            out.push((first, e.id));
        } else {
            seen.insert((e.supplier, e.number.clone()), e.id);
        }
    }
    out
}

/// A year of supplier invoices with planted duplicates. Returns suppliers, entries and the planted
/// pairs (first entry, duplicate entry).
pub fn generate(seed: u64) -> (Vec<Supplier>, Vec<Entry>, Vec<(usize, usize)>) {
    let mut rng = Rng::new(seed);
    let names = [
        "Phát", "Thịnh", "Hưng", "An", "Lộc", "Tín", "Nam", "Việt", "Minh", "Phúc", "Đạt", "Long",
        "Hòa", "Gia", "Kim", "Sơn", "Trí", "Bảo", "Tâm", "Quang",
    ];
    let mut suppliers: Vec<Supplier> = Vec::new();
    for (i, n) in names.iter().enumerate() {
        for (j, kind) in ["Công ty TNHH Mẫu", "Công ty CP Mẫu"].iter().enumerate() {
            let id = suppliers.len();
            let name = format!("{kind} {n} {}", ["Xanh", "Đỏ"][j]);
            suppliers.push(Supplier {
                id,
                name,
                tax_code: Some(format!("{:010}", 100 + i * 2 + j)),
            });
        }
    }
    // Ten suppliers entered a second time: shorter name, half of them without the tax code.
    let originals = suppliers.len();
    for k in 0..10 {
        let s = suppliers[k * 4].clone();
        let id = suppliers.len();
        let short = s
            .name
            .replace("Công ty TNHH", "CTY")
            .replace("Công ty CP", "CTY CP");
        let name = if k % 2 == 0 {
            text::fold(&short).to_uppercase()
        } else {
            short
        };
        suppliers.push(Supplier {
            id,
            name,
            tax_code: if k % 2 == 0 { s.tax_code.clone() } else { None },
        });
    }
    let mut entries: Vec<Entry> = Vec::new();
    let mut counters = vec![1000 + rng.range(0, 5000); originals];
    let push = |entries: &mut Vec<Entry>, supplier, number: String, day, amount| {
        let id = entries.len();
        entries.push(Entry {
            id,
            supplier,
            number,
            day,
            amount,
        });
        id
    };
    #[allow(clippy::needless_range_loop)] // `s` is the supplier id, used for more than indexing
    for s in 0..originals {
        let series = format!(
            "1C26T{}{}",
            (b'A' + (s % 26) as u8) as char,
            (b'A' + (s / 26) as u8) as char
        );
        // Monthly fixed fee (rent, service): same amount, consecutive numbers.
        if s % 5 == 0 {
            let fee = 1_000 * rng.range(5_000, 60_000);
            for month in 0..12 {
                counters[s] += 1;
                push(
                    &mut entries,
                    s,
                    format!("{series}-{:08}", counters[s]),
                    month * 30 + 3,
                    fee,
                );
            }
        }
        for _ in 0..rng.range(60, 160) {
            counters[s] += rng.range(1, 4);
            push(
                &mut entries,
                s,
                format!("{series}-{:08}", counters[s]),
                rng.range(0, 365),
                1_000 * rng.range(200, 400_000),
            );
        }
    }
    let mut planted = Vec::new();
    let mut candidates: Vec<usize> = (0..entries.len()).collect();
    rng.shuffle(&mut candidates);
    for k in 0..40 {
        let a = entries[candidates[k]].clone();
        let mut number = a.number.clone();
        let digits_at = number.rfind('-').unwrap() + 1;
        match k % 5 {
            0 => number = number[digits_at..].trim_start_matches('0').to_string(), // series and zeros left out
            1 => {
                // two neighbouring digits swapped
                let mut chars: Vec<char> = number.chars().collect();
                let n = chars.len();
                let i = n - 2 - rng.range(0, 3) as usize;
                if chars[i] == chars[i + 1] {
                    chars[i + 1] = if chars[i] == '9' { '0' } else { '9' };
                    number = chars.into_iter().collect();
                    // a changed digit is a one-digit difference: keep it within a week
                } else {
                    chars.swap(i, i + 1);
                    number = chars.into_iter().collect();
                }
            }
            2 => number = number.replace('-', " ").to_lowercase(),
            3 => number = number.replacen("-0", "-O", 1),
            _ => {}
        }
        // Half go in under the supplier's second record, when it has one.
        let second_record = (0..10).find(|j| j * 4 == a.supplier).map(|j| originals + j);
        let supplier = match second_record {
            Some(s) if rng.chance(0.5) || k % 5 == 4 => s,
            _ => a.supplier,
        };
        // The system refuses a number the supplier record already has, so such a typo never gets in.
        if entries
            .iter()
            .any(|e| e.supplier == supplier && e.number == number)
        {
            number = a.number[digits_at..].trim_start_matches('0').to_string();
        }
        let amount = if rng.chance(0.25) {
            (a.amount as f64 * 1.08).round() as i64
        } else {
            a.amount
        };
        let id = push(
            &mut entries,
            supplier,
            number,
            a.day + rng.range(0, 6),
            amount,
        );
        planted.push((a.id, id));
    }
    (suppliers, entries, planted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_compared_the_way_people_mistype_them() {
        assert_eq!(
            compare_numbers("1C26TAA-00001234", "1234"),
            NumberMatch::Same
        );
        assert_eq!(
            compare_numbers("1C26TAA-00001234", "1c26taa 0OO1234"),
            NumberMatch::Same
        );
        assert_eq!(
            compare_numbers("1C26TAA-00001234", "1C26TAA-00001324"),
            NumberMatch::Typo
        );
        assert_eq!(
            compare_numbers("1C26TAA-00001234", "1C26TAA-00001235"),
            NumberMatch::OneDigit
        );
        assert_eq!(
            compare_numbers("1C26TAA-00001234", "1C26TAA-00009876"),
            NumberMatch::Different
        );
    }

    #[test]
    fn supplier_records_with_legal_words_or_tax_code_are_one_company() {
        assert_eq!(name_key("Công ty TNHH Mẫu Phát"), name_key("CTY MAU PHAT"));
        let s = vec![
            Supplier {
                id: 0,
                name: "Công ty TNHH Mẫu Phát".into(),
                tax_code: Some("0000000001".into()),
            },
            Supplier {
                id: 1,
                name: "CTY MAU PHAT".into(),
                tax_code: None,
            },
            Supplier {
                id: 2,
                name: "Công ty TNHH Mẫu Tín".into(),
                tax_code: Some("0000000002".into()),
            },
        ];
        let g = supplier_groups(&s);
        assert_eq!(g[0], g[1]);
        assert_ne!(g[0], g[2]);
    }

    #[test]
    fn monthly_invoices_are_not_duplicates() {
        let s = vec![Supplier {
            id: 0,
            name: "Công ty Mẫu".into(),
            tax_code: None,
        }];
        let e: Vec<Entry> = (0..12)
            .map(|m| Entry {
                id: m,
                supplier: 0,
                number: format!("1C26TAA-{:08}", 500 + m),
                day: m as i64 * 30,
                amount: 15_000_000,
            })
            .collect();
        assert!(find_duplicates(&s, &e).is_empty());
    }

    #[test]
    fn finds_planted_duplicates_that_the_system_check_misses() {
        let (s, e, planted) = generate(3);
        let found: Vec<(usize, usize)> = find_duplicates(&s, &e)
            .iter()
            .map(|p| (p.first, p.second))
            .collect();
        let hits = planted.iter().filter(|p| found.contains(p)).count();
        assert!(hits >= 38, "{hits} of {}", planted.len());
        assert!(
            found.len() - hits <= 3,
            "{} other pairs",
            found.len() - hits
        );
        assert!(system_check(&e).is_empty());
    }
}
