//! What customers like and dislike, by aspect, from review text, without a model.
//!
//! Reviews are split into clauses ("Hàng tốt nhưng giao chậm" is two). Each clause gets an aspect from
//! keywords and a sentiment from a small Vietnamese lexicon with negation ("không tệ" is good) and
//! intensifiers ("rất", "quá"). Every count can be traced back to the clause that produced it.

use czai::ml::Rng;
use czai::text;
use serde_json::Value;
use std::collections::BTreeMap;

pub const ASPECTS: &[(&str, &str, &[&str])] = &[
    (
        "delivery",
        "Giao hàng",
        &[
            "giao",
            "giao hàng",
            "ship",
            "shipper",
            "vận chuyển",
            "nhận hàng",
            "đúng hẹn",
            "đợi",
        ],
    ),
    (
        "packaging",
        "Đóng gói",
        &["đóng gói", "gói", "hộp", "bọc", "chống sốc", "thùng"],
    ),
    (
        "quality",
        "Chất lượng",
        &[
            "chất lượng",
            "hàng",
            "sản phẩm",
            "máy",
            "vải",
            "pin",
            "màu",
            "chạy",
            "dùng",
            "bền",
            "chụp",
            "nút",
            "âm thanh",
            "đường may",
            "lỗi",
        ],
    ),
    (
        "price",
        "Giá",
        &["giá", "rẻ", "đắt", "mắc", "tiền", "tầm giá", "hời"],
    ),
    (
        "service",
        "Phục vụ",
        &[
            "nhân viên",
            "tư vấn",
            "shop trả lời",
            "trả lời",
            "thái độ",
            "chăm sóc",
            "bảo hành",
            "đổi hàng",
            "nhiệt tình",
            "gọi",
        ],
    ),
];

const POSITIVE: &[&str] = &[
    "tốt",
    "nhanh",
    "đẹp",
    "bền",
    "rẻ",
    "hời",
    "nhiệt tình",
    "chắc chắn",
    "cẩn thận",
    "kỹ",
    "ổn",
    "tuyệt vời",
    "xuất sắc",
    "hài lòng",
    "êm",
    "trâu",
    "thân thiện",
    "đúng hẹn",
    "chuyên nghiệp",
    "xứng đáng",
    "ủng hộ",
    "nhanh gọn",
    "chuẩn",
    "ưng",
    "không sao",
];
const NEGATIVE: &[&str] = &[
    "chậm",
    "tệ",
    "kém",
    "hỏng",
    "lỗi",
    "móp",
    "méo",
    "vỡ",
    "đắt",
    "mắc",
    "lồi lõm",
    "lòm",
    "lâu",
    "rách",
    "phai",
    "kêu to",
    "ồn",
    "mỏng",
    "sơ sài",
    "thất vọng",
    "không giống",
    "mãi chưa",
    "không ai",
    "thô lỗ",
    "cáu",
];
const NEGATORS: &[&str] = &["không", "chẳng", "chưa", "ko", "k", "hông", "chả"];
const INTENSIFIERS: &[&str] = &["rất", "quá", "cực", "siêu", "cực kỳ", "hơi"];
const SPLITTERS: &[&str] = &["nhưng", "tuy nhiên", "còn", "mà", "song"];

/// Lowercased words; without accents if the review was typed without them, so the lexicon matches
/// either way without merging "gặp" and "gấp" in reviews that do have accents.
fn tokens(s: &str, accented: bool) -> Vec<String> {
    if accented {
        text::nfc(&s.to_lowercase())
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect()
    } else {
        text::words(s)
    }
}

fn has_accents(s: &str) -> bool {
    tokens(s, true) != text::words(s)
}

/// Single words that, without accents, are also other common words: "goi" is gói and gọi, "loi" is
/// lỗi and lời, "hoi" is hời and hỏi, "em" is êm and the pronoun. In reviews typed without accents
/// they are ignored, as keywords and as sentiment words.
const AMBIGUOUS_WITHOUT_ACCENTS: &[&str] = &[
    "goi", "loi", "hop", "gia", "hoi", "em", "mac", "on", "ung", "ky",
];

fn usable(phrase: &str, accented: bool) -> bool {
    accented
        || tokens(phrase, false).len() > 1
        || !AMBIGUOUS_WITHOUT_ACCENTS.contains(&text::fold(phrase).as_str())
}

/// Positions where `phrase` starts in `words`.
fn find(words: &[String], phrase: &str, accented: bool) -> Vec<usize> {
    let p = tokens(phrase, accented);
    if p.is_empty() || p.len() > words.len() {
        return vec![];
    }
    (0..=words.len() - p.len())
        .filter(|&i| words[i..i + p.len()] == p[..])
        .collect()
}

/// Clauses: sentences split again at "nhưng", "tuy nhiên", "còn", commas.
pub fn clauses(review: &str) -> Vec<String> {
    let mut out = Vec::new();
    for sentence in text::sentences(review) {
        for part in sentence.split([',', ';']) {
            let mut current = String::new();
            for word in part.split_whitespace() {
                let w = text::fold(word);
                if SPLITTERS.iter().any(|s| text::fold(s) == w) && !current.trim().is_empty() {
                    out.push(current.trim().to_string());
                    current.clear();
                    continue;
                }
                current.push_str(word);
                current.push(' ');
            }
            if !current.trim().is_empty() {
                out.push(current.trim().trim_end_matches(['.', '!', '?']).to_string());
            }
        }
    }
    out
}

/// Sentiment of one clause: positive above 0, negative below, 0 when no sentiment word is found.
pub fn sentiment(clause: &str, accented: bool) -> f64 {
    let words = tokens(clause, accented);
    let mut score = 0.0;
    let mut hits: Vec<(usize, usize, f64)> = Vec::new(); // (start, len, sign)
    for (lexicon, sign) in [(POSITIVE, 1.0), (NEGATIVE, -1.0)] {
        for phrase in lexicon.iter().filter(|p| usable(p, accented)) {
            let len = tokens(phrase, accented).len();
            for start in find(&words, phrase, accented) {
                hits.push((start, len, sign));
            }
        }
    }
    // Longer phrases win over the words inside them ("không sao" over "không").
    hits.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut taken = vec![false; words.len()];
    for (start, len, sign) in hits {
        if taken[start..start + len].iter().any(|t| *t) {
            continue;
        }
        taken[start..start + len].iter_mut().for_each(|t| *t = true);
        let before = &words[start.saturating_sub(3)..start];
        let negated = before.iter().any(|w| {
            NEGATORS
                .iter()
                .any(|n| tokens(n, accented).first() == Some(w))
        });
        let intense = before.iter().any(|w| {
            INTENSIFIERS
                .iter()
                .any(|n| tokens(n, accented).first() == Some(w))
        });
        // "không tệ" is good, but not as good as "tốt".
        let value = if negated { -sign * 0.6 } else { sign };
        score += value * if intense { 1.5 } else { 1.0 };
    }
    score
}

/// Aspects a clause talks about, by keyword. Longer keywords claim their words first, so "hàng" in
/// "giao hàng" counts for delivery, not quality.
pub fn aspects(clause: &str, accented: bool) -> Vec<&'static str> {
    let words = tokens(clause, accented);
    let mut matches: Vec<(usize, usize, &'static str)> = Vec::new();
    for (aspect, _, keys) in ASPECTS {
        for k in *keys {
            let len = tokens(k, accented).len();
            if !usable(k, accented) {
                continue;
            }
            for start in find(&words, k, accented) {
                matches.push((start, len, aspect));
            }
        }
    }
    matches.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut taken = vec![false; words.len()];
    let mut found: Vec<&'static str> = Vec::new();
    for (start, len, aspect) in matches {
        if taken[start..start + len].iter().any(|t| *t) {
            continue;
        }
        taken[start..start + len].iter_mut().for_each(|t| *t = true);
        if !found.contains(&aspect) {
            found.push(aspect);
        }
    }
    found
}

#[derive(Debug, Clone, PartialEq)]
pub struct Opinion {
    pub aspect: &'static str,
    pub sign: i8,
    pub clause: String,
}

/// Opinions in one review. A clause about several aspects counts for each; a clause with sentiment
/// but no aspect ("rất hài lòng") is attributed to the aspect of the clause before it, if any.
pub fn opinions(review: &str) -> Vec<Opinion> {
    let accented = has_accents(review);
    let mut out: Vec<(Opinion, f64)> = Vec::new();
    let mut last: Vec<&'static str> = Vec::new();
    for clause in clauses(review) {
        let s = sentiment(&clause, accented);
        let mut found = aspects(&clause, accented);
        if found.is_empty() {
            found = last.clone();
        } else {
            last = found.clone();
        }
        if s == 0.0 {
            continue;
        }
        let sign = if s > 0.0 { 1 } else { -1 };
        for aspect in found {
            // One opinion per aspect per review: the clause with the stronger sentiment wins.
            match out.iter_mut().find(|(o, _)| o.aspect == aspect) {
                Some((o, strength)) if s.abs() > *strength => {
                    *o = Opinion {
                        aspect,
                        sign,
                        clause: clause.clone(),
                    };
                    *strength = s.abs();
                }
                Some(_) => {}
                None => out.push((
                    Opinion {
                        aspect,
                        sign,
                        clause: clause.clone(),
                    },
                    s.abs(),
                )),
            }
        }
    }
    let out: Vec<Opinion> = out.into_iter().map(|(o, _)| o).collect();
    out
}

#[derive(Debug, Default, Clone)]
pub struct Tally {
    pub positive: usize,
    pub negative: usize,
    pub examples: Vec<String>,
}

pub fn summarise(reviews: &[String]) -> BTreeMap<&'static str, Tally> {
    let mut out: BTreeMap<&'static str, Tally> = BTreeMap::new();
    for r in reviews {
        for o in opinions(r) {
            let t = out.entry(o.aspect).or_default();
            if o.sign > 0 {
                t.positive += 1;
            } else {
                t.negative += 1;
                if t.examples.len() < 3 {
                    t.examples.push(o.clause);
                }
            }
        }
    }
    out
}

// ---- synthetic reviews ------------------------------------------------------------------

const CLAUSES: &[(&str, i8, &[&str])] = &[
    (
        "delivery",
        1,
        &[
            "giao hàng nhanh",
            "shipper thân thiện",
            "giao đúng hẹn",
            "nhận hàng sau 2 ngày, rất nhanh",
        ],
    ),
    (
        "delivery",
        -1,
        &[
            "giao hàng chậm",
            "đợi cả tuần mới nhận hàng",
            "shipper thái độ cáu",
            "giao lâu quá",
        ],
    ),
    (
        "packaging",
        1,
        &["đóng gói cẩn thận", "hộp chắc chắn", "bọc chống sốc kỹ"],
    ),
    (
        "packaging",
        -1,
        &["đóng gói sơ sài", "hộp bị móp", "thùng rách hết"],
    ),
    (
        "quality",
        1,
        &[
            "chất lượng tốt",
            "máy chạy êm",
            "vải đẹp",
            "pin trâu",
            "hàng bền",
        ],
    ),
    (
        "quality",
        -1,
        &[
            "chất lượng kém",
            "máy bị lỗi",
            "vải mỏng",
            "màu không giống hình",
            "dùng 3 ngày đã hỏng",
        ],
    ),
    (
        "price",
        1,
        &["giá rẻ", "giá hời", "đáng tiền", "xứng đáng với giá tiền"],
    ),
    (
        "price",
        -1,
        &["giá đắt", "giá hơi mắc", "tiền nào của nấy, đắt"],
    ),
    (
        "service",
        1,
        &[
            "nhân viên tư vấn nhiệt tình",
            "shop trả lời nhanh",
            "chăm sóc khách chuyên nghiệp",
        ],
    ),
    (
        "service",
        -1,
        &[
            "nhân viên thái độ kém",
            "nhắn tin không ai trả lời",
            "bảo hành mãi chưa xong",
        ],
    ),
];

/// Reviews of 1-3 clauses with known labels; some typed without accents.
pub fn generate(n: usize, seed: u64) -> Vec<(String, BTreeMap<String, i8>)> {
    let mut rng = Rng::new(seed);
    (0..n)
        .map(|_| {
            let mut labels = BTreeMap::new();
            let mut parts = Vec::new();
            for _ in 0..rng.range(1, 4) {
                let (aspect, sign, options) = rng.pick(CLAUSES);
                if labels.contains_key(*aspect) {
                    continue;
                }
                labels.insert(aspect.to_string(), *sign);
                parts.push(rng.pick(options).to_string());
            }
            let joiner = if rng.chance(0.5) { ", " } else { ". " };
            let mut review = parts.join(joiner);
            if rng.chance(0.3) {
                review = text::fold(&review);
            }
            (review, labels)
        })
        .collect()
}

pub fn handwritten() -> Vec<(String, BTreeMap<String, i8>)> {
    let raw: Value =
        serde_json::from_str(include_str!("../data/handwritten.json")).expect("handwritten.json");
    raw.as_array()
        .expect("array")
        .iter()
        .map(|r| {
            let labels = r["labels"]
                .as_object()
                .expect("labels")
                .iter()
                .map(|(k, v)| (k.clone(), v.as_i64().unwrap_or(0) as i8))
                .collect();
            (r["text"].as_str().unwrap_or_default().to_string(), labels)
        })
        .collect()
}

/// (aspect opinions right, opinions expected, opinions found that were not expected)
pub fn evaluate(set: &[(String, BTreeMap<String, i8>)]) -> (usize, usize, usize) {
    let (mut right, mut expected, mut extra) = (0, 0, 0);
    for (review, labels) in set {
        let found = opinions(review);
        expected += labels.len();
        for (aspect, sign) in labels {
            right += usize::from(found.iter().any(|o| o.aspect == aspect && o.sign == *sign));
        }
        extra += found
            .iter()
            .filter(|o| !labels.contains_key(o.aspect))
            .count();
    }
    (right, expected, extra)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_contrasts_into_clauses() {
        assert_eq!(
            clauses("Hàng tốt nhưng giao chậm quá, đợi cả tuần."),
            vec!["Hàng tốt", "giao chậm quá", "đợi cả tuần"]
        );
    }

    #[test]
    fn negation_flips_and_softens() {
        assert!(sentiment("không tệ", true) > 0.0);
        assert!(sentiment("không tệ", true) < sentiment("tốt", true));
        assert!(sentiment("không hài lòng", true) < 0.0);
        assert!(sentiment("rất tốt", true) > sentiment("tốt", true));
        assert!(sentiment("khong hai long", false) < 0.0);
    }

    #[test]
    fn one_review_can_praise_one_aspect_and_criticise_another() {
        let o = opinions("Hàng tốt nhưng giao chậm quá.");
        assert!(o.contains(&Opinion {
            aspect: "quality",
            sign: 1,
            clause: "Hàng tốt".into()
        }));
        assert!(o.iter().any(|x| x.aspect == "delivery" && x.sign == -1));
    }

    #[test]
    fn most_generated_opinions_are_read_right() {
        let (right, expected, _) = evaluate(&generate(400, 3));
        assert!(right as f64 >= 0.85 * expected as f64, "{right}/{expected}");
    }

    #[test]
    fn most_handwritten_opinions_are_read_right() {
        let (right, expected, extra) = evaluate(&handwritten());
        assert!(
            right as f64 >= 0.75 * expected as f64,
            "{right}/{expected}, {extra} extra"
        );
    }
}
