//! Supplier product names matched to your catalogue, with sizes and pack counts checked.
//!
//! "ST KĐ 180ML L4" and "Sữa tươi không đường 180ml (lốc 4)" are the same product; "Sữa tươi không
//! đường 1L" is not. Names are compared by character trigrams after removing accents and expanding
//! trade abbreviations, but a candidate with a different size or pack count is never a match, however
//! similar its name. Unsure lines go to a person with the top three candidates.

use czai::ml::Rng;
use czai::search::{TfIdf, cosine};
use czai::text;

/// Size in millilitres or grams, and how many in the pack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub amount: Option<(f64, &'static str)>,
    pub pack: Option<u32>,
    /// A number we could not read as a size or pack ("thùg 24", "500" without a unit). It might
    /// change which product this is, so such a line is never matched automatically.
    pub unread: bool,
}

const ABBREVIATIONS: &[(&str, &str)] = &[
    ("st", "sua tuoi"),
    ("kd", "khong duong"),
    ("cd", "co duong"),
    ("ns", "nuoc suoi"),
    ("nm", "nuoc mam"),
    ("bg", "bot giat"),
    ("nrc", "nuoc rua chen"),
    ("dt", "duong trang"),
    ("tx", "tra xanh"),
    ("cf", "ca phe"),
];

const PACK_WORDS: &[&str] = &["loc", "thung", "hop", "goi"];
const UNIT_WORDS: &[&str] = &["ml", "l", "lit", "litre", "g", "gr", "gram", "kg"];

fn number(s: &str) -> Option<f64> {
    s.replace(',', ".").parse().ok()
}

/// Reads "500ml", "0,5L", "1.5 lít", "1000g", "1kg", "lốc 4", "L4", "x24", "thùng 24".
pub fn size(name: &str) -> Size {
    let words: Vec<String> = text::fold(name)
        .split(|c: char| c.is_whitespace() || c == '(' || c == ')' || c == '/')
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect();
    let (mut amount, mut pack) = (None, None);
    let mut used = vec![false; words.len()];
    for (i, w) in words.iter().enumerate() {
        let split = w
            .find(|c: char| !(c.is_ascii_digit() || c == ',' || c == '.'))
            .unwrap_or(w.len());
        let (num, glued_unit) = w.split_at(split);
        let (unit, unit_is_next) = if glued_unit.is_empty() {
            (words.get(i + 1).map(String::as_str).unwrap_or(""), true)
        } else {
            (glued_unit, false)
        };
        if let Some(n) = number(num).filter(|_| !num.is_empty()) {
            let found = match unit {
                "ml" => Some((n, "ml")),
                "l" | "lit" | "litre" => Some((n * 1000.0, "ml")),
                "g" | "gr" | "gram" => Some((n, "g")),
                "kg" => Some((n * 1000.0, "g")),
                _ => None,
            };
            if found.is_some() {
                amount = found;
                used[i] = true;
                if unit_is_next {
                    used[i + 1] = true;
                }
                continue;
            }
        }
        // Manufacture and expiry dates do not change the product: "NSX 2026", "HSD 12/2027".
        if matches!(w.as_str(), "nsx" | "hsd") {
            for u in used.iter_mut().skip(i + 1).take(2) {
                *u = true;
            }
        }
        if PACK_WORDS.contains(&w.as_str())
            && let Some(n) = words.get(i + 1).and_then(|n| n.parse::<u32>().ok())
        {
            pack = Some(n);
            used[i + 1] = true;
        }
        // "x4", "l4", "t24".
        if let Some(n) = pack_token(w) {
            pack = Some(n);
            used[i] = true;
        }
    }
    let unread = words
        .iter()
        .zip(&used)
        .any(|(w, used)| !used && w.chars().any(|c| c.is_ascii_digit()));
    Size {
        amount,
        pack,
        unread,
    }
}

fn pack_token(w: &str) -> Option<u32> {
    let rest = w.strip_prefix(['x', 'l', 't'])?;
    if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    rest.parse().ok()
}

/// Name words without accents, sizes, packs or punctuation, with trade abbreviations expanded.
pub fn name_key(name: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for w in text::words(name) {
        if w.chars().next().is_some_and(|c| c.is_ascii_digit())
            || UNIT_WORDS.contains(&w.as_str())
            || matches!(w.as_str(), "loc" | "thung" | "x")
            || pack_token(&w).is_some()
        {
            continue;
        }
        match ABBREVIATIONS.iter().find(|(a, _)| *a == w) {
            Some((_, full)) => out.extend(full.split(' ').map(str::to_string)),
            None => out.push(w),
        }
    }
    out.join(" ")
}

fn grams(s: &str) -> Vec<String> {
    text::char_ngrams(s, 3)
}

/// Every word of the catalogue name appears in the supplier's name; one missing or extra letter
/// is forgiven in words of four letters or more.
pub fn covers(line_key: &str, catalogue_key: &str) -> bool {
    let line: Vec<&str> = line_key.split(' ').collect();
    catalogue_key.split(' ').all(|w| {
        line.iter()
            .any(|l| *l == w || (w.len() >= 4 && text::levenshtein(l, w) <= 1))
    })
}

#[derive(Debug, Clone, PartialEq)]
pub enum Decision {
    Match(usize),
    /// Top candidates for a person, with scores.
    Ask(Vec<(usize, f64)>),
    NotInCatalogue,
}

pub struct Matcher {
    catalogue: Vec<String>,
    keys: Vec<String>,
    sizes: Vec<Size>,
    tfidf: TfIdf,
    vectors: Vec<czai::search::Sparse>,
}

pub const ACCEPT: f64 = 0.55;
pub const MARGIN: f64 = 0.08;
pub const NOTHING_BELOW: f64 = 0.3;

impl Matcher {
    pub fn new(catalogue: &[&str]) -> Self {
        let keys: Vec<String> = catalogue.iter().map(|c| name_key(c)).collect();
        let tfidf = TfIdf::fit(&keys.iter().map(|k| grams(k)).collect::<Vec<_>>());
        let vectors = keys.iter().map(|k| tfidf.vector(&grams(k))).collect();
        let sizes = catalogue.iter().map(|c| size(c)).collect();
        Matcher {
            catalogue: catalogue.iter().map(|s| s.to_string()).collect(),
            keys,
            sizes,
            tfidf,
            vectors,
        }
    }

    pub fn name(&self, i: usize) -> &str {
        &self.catalogue[i]
    }

    /// Candidates whose size and pack do not contradict the line, by name similarity. When the line
    /// has a number we could not read, every size stays a candidate.
    pub fn candidates(&self, line: &str) -> Vec<(usize, f64)> {
        let v = self.tfidf.vector(&grams(&name_key(line)));
        let s = size(line);
        let fits = |c: &Size| {
            if s.unread {
                return true;
            }
            let amount_ok = match (s.amount, c.amount) {
                (Some(a), Some(b)) => a.1 == b.1 && (a.0 - b.0).abs() < 1e-6,
                (None, None) => true,
                _ => false,
            };
            let pack_ok = s.pack.unwrap_or(1) == c.pack.unwrap_or(1);
            amount_ok && pack_ok
        };
        let mut out: Vec<(usize, f64)> = (0..self.catalogue.len())
            .filter(|&i| fits(&self.sizes[i]))
            .map(|i| (i, cosine(&v, &self.vectors[i])))
            .filter(|c| c.1 > 0.0)
            .collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1));
        out
    }

    /// A match needs a clear winner whose every name word the supplier also wrote: "Sữa tươi 1L"
    /// fits both "có đường" and "không đường", so a person picks.
    pub fn decide(&self, line: &str) -> Decision {
        let c = self.candidates(line);
        let Some(&(top, best)) = c.first() else {
            return Decision::NotInCatalogue;
        };
        if best < NOTHING_BELOW {
            return Decision::NotInCatalogue;
        }
        let second = c.get(1).map_or(0.0, |x| x.1);
        if best >= ACCEPT
            && best - second >= MARGIN
            && covers(&name_key(line), &self.keys[top])
            && !size(line).unread
        {
            Decision::Match(top)
        } else {
            Decision::Ask(c.into_iter().take(3).collect())
        }
    }
}

pub const CATALOGUE: &[&str] = &[
    "Nước suối 500ml",
    "Nước suối 1,5L",
    "Nước suối 500ml (thùng 24)",
    "Sữa tươi không đường 180ml (lốc 4)",
    "Sữa tươi có đường 180ml (lốc 4)",
    "Sữa tươi không đường 1L",
    "Sữa tươi có đường 1L",
    "Dầu ăn 1L",
    "Dầu ăn 2L",
    "Dầu ăn 5L",
    "Đường trắng 1kg",
    "Đường trắng 500g",
    "Đường vàng 1kg",
    "Nước mắm 500ml",
    "Nước mắm 750ml",
    "Bột giặt 3kg",
    "Bột giặt 6kg",
    "Nước rửa chén 750ml",
    "Nước rửa chén 1,5L",
    "Mì gói tôm chua cay (thùng 30)",
    "Mì gói gà (thùng 30)",
    "Trà xanh 450ml",
    "Trà xanh 450ml (lốc 6)",
    "Cà phê hòa tan (hộp 20)",
    "Cà phê rang xay 500g",
    "Gạo thơm 5kg",
    "Gạo thơm 10kg",
    "Bột ngọt 400g",
    "Bột ngọt 1kg",
    "Hạt nêm 400g",
    "Nước tương 500ml",
    "Tương ớt 250g",
    "Khăn giấy hộp",
    "Giấy vệ sinh (lốc 10)",
    "Nước xả vải 1,8L",
];

/// Replaces `from` only where it is not glued to a letter, digit, comma or dot, so "500ml" inside
/// "1500ml" is left alone.
fn replace_token(s: &str, from: &str, to: &str) -> String {
    let glued = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == ',' || c == '.');
    let mut out = String::new();
    let mut last = 0;
    for (pos, _) in s.match_indices(from) {
        if glued(s[..pos].chars().next_back()) || glued(s[pos + from.len()..].chars().next()) {
            continue;
        }
        out.push_str(&s[last..pos]);
        out.push_str(to);
        last = pos + from.len();
    }
    out.push_str(&s[last..]);
    out
}

/// Supplier lines written from catalogue items (truth = index) plus lines for products we do not stock.
pub fn supplier_lines(n: usize, seed: u64) -> Vec<(String, Option<usize>)> {
    let mut rng = Rng::new(seed);
    let unknown = [
        "Nước ngọt có ga 330ml (lốc 6)",
        "Bánh quy bơ 400g",
        "Kem đánh răng 180g",
        "Dầu gội 650ml",
        "Sữa chua uống 180ml (lốc 4)",
    ];
    (0..n)
        .map(|_| {
            if rng.chance(0.1) {
                return (rng.pick(&unknown).to_string(), None);
            }
            let i = rng.range(0, CATALOGUE.len() as i64) as usize;
            let mut s = CATALOGUE[i].to_string();
            if rng.chance(0.5) {
                s = text::fold(&s);
            }
            if rng.chance(0.5) {
                s = s.to_uppercase();
            }
            let swaps: &[(&str, &[&str])] = &[
                ("1,5L", &["1.5L", "1,5 lit", "1500ml"]),
                ("500ml", &["0,5L", "500 ML", "0.5 lit"]),
                ("1L", &["1 lit", "1000ml"]),
                ("1kg", &["1000g", "1 kg"]),
                ("(lốc 4)", &["L4", "x4"]),
                ("(lốc 6)", &["L6", "x6"]),
                ("(thùng 24)", &["T24", "thùng 24"]),
                ("(thùng 30)", &["T30", "x30"]),
                ("Sữa tươi", &["ST"]),
                ("không đường", &["KĐ", "KD"]),
                ("Nước suối", &["NS"]),
            ];
            for (from, to) in swaps {
                for variant in [
                    from.to_string(),
                    text::fold(from),
                    from.to_uppercase(),
                    text::fold(from).to_uppercase(),
                ] {
                    if s.contains(&variant) && rng.chance(0.6) {
                        s = replace_token(&s, &variant, rng.pick(to));
                    }
                }
            }
            // Things the matcher was not written for: extra words, a missing word, words run together.
            if rng.chance(0.15) {
                s = format!(
                    "{s} {}",
                    rng.pick(&["hàng mới", "loại 1", "NSX 2026", "date xa", "KM", "giá sỉ"])
                );
            }
            let is_name_word = |w: &str| {
                let f = text::fold(w);
                w.chars().all(char::is_alphabetic)
                    && w.chars().count() >= 2
                    && !UNIT_WORDS.contains(&f.as_str())
                    && !PACK_WORDS.contains(&f.as_str())
            };
            let parts: Vec<String> = s.split(' ').map(str::to_string).collect();
            let name_words: Vec<usize> = (0..parts.len())
                .filter(|&j| is_name_word(&parts[j]))
                .collect();
            let pairs: Vec<usize> = name_words
                .iter()
                .copied()
                .filter(|j| name_words.contains(&(j + 1)))
                .collect();
            if name_words.len() >= 3 && rng.chance(0.1) {
                let drop = *rng.pick(&name_words[1..]);
                s = parts
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != drop)
                    .map(|(_, w)| w.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
            } else if !pairs.is_empty() && rng.chance(0.05) {
                let glue = *rng.pick(&pairs);
                s = parts
                    .iter()
                    .enumerate()
                    .map(|(j, w)| {
                        if j == glue + 1 || j == 0 {
                            w.clone()
                        } else {
                            format!(" {w}")
                        }
                    })
                    .collect();
            }
            // A typo: one letter dropped from a long word.
            if rng.chance(0.15) {
                let words: Vec<String> = s.split(' ').map(str::to_string).collect();
                let long: Vec<usize> = (0..words.len())
                    .filter(|&w| {
                        words[w].chars().count() >= 5 && words[w].chars().all(char::is_alphabetic)
                    })
                    .collect();
                if !long.is_empty() {
                    let w = *rng.pick(&long);
                    let chars: Vec<char> = words[w].chars().collect();
                    let k = rng.range(1, chars.len() as i64 - 1) as usize;
                    let typo: String = chars
                        .iter()
                        .enumerate()
                        .filter(|(j, _)| *j != k)
                        .map(|(_, c)| c)
                        .collect();
                    s = words
                        .iter()
                        .enumerate()
                        .map(|(j, x)| if j == w { typo.clone() } else { x.clone() })
                        .collect::<Vec<_>>()
                        .join(" ");
                }
            }
            (s, Some(i))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sizes_in_any_notation() {
        assert_eq!(size("NUOC SUOI 0,5L").amount, Some((500.0, "ml")));
        assert_eq!(size("Nước suối 1.5 lít").amount, Some((1500.0, "ml")));
        assert_eq!(
            size("Duong trang 1000g").amount,
            size("Đường trắng 1kg").amount
        );
        assert_eq!(size("ST KĐ 180ML L4").pack, Some(4));
        assert_eq!(size("Mì gói gà (thùng 30)").pack, Some(30));
        assert!(!size("Mì gói gà (thùng 30)").unread);
        assert!(size("NƯỚC SUỐI 500ML thùg 24").unread);
        assert!(size("Nước tương 500").unread);
        assert!(!size("Trà xanh 450ml NSX 2026").unread);
    }

    #[test]
    fn abbreviations_expand_to_catalogue_words() {
        assert_eq!(name_key("ST KĐ 180ML L4"), "sua tuoi khong duong");
        assert_eq!(
            name_key("Sữa tươi không đường 180ml (lốc 4)"),
            "sua tuoi khong duong"
        );
    }

    #[test]
    fn a_different_size_is_never_a_match() {
        let m = Matcher::new(CATALOGUE);
        assert_eq!(m.decide("ST KĐ 180ML L4"), Decision::Match(3));
        assert_eq!(m.decide("SUA TUOI KHONG DUONG 1000ML"), Decision::Match(5));
        assert!(!matches!(
            m.decide("Sữa tươi không đường 110ml (lốc 4)"),
            Decision::Match(_)
        ));
    }

    #[test]
    fn a_name_that_fits_two_products_goes_to_a_person() {
        let m = Matcher::new(CATALOGUE);
        let Decision::Ask(c) = m.decide("Sữa tươi 1L") else {
            panic!("should ask")
        };
        assert_eq!(c.len(), 2);
        assert_eq!(m.decide("ST KĐ 1 lit"), Decision::Match(5));
        // Words run together: the right product is offered first, but a person confirms.
        assert!(matches!(m.decide("Nuoc ruachen 750ml"), Decision::Ask(c) if c[0].0 == 17));
    }

    #[test]
    fn automatic_matches_are_right_on_generated_lines() {
        let m = Matcher::new(CATALOGUE);
        let lines = supplier_lines(400, 3);
        let mut wrong = 0;
        let mut matched = 0;
        for (line, truth) in &lines {
            if let Decision::Match(i) = m.decide(line) {
                matched += 1;
                wrong += usize::from(Some(i) != *truth);
            }
        }
        assert!(wrong == 0, "{wrong} wrong of {matched}");
        assert!(matched >= 300, "{matched} matched automatically");
    }
}
