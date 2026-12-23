//! The same customer, entered several times: found without a model, and every match explained.
//!
//! 1. Normalise: names without accents and legal-form words, phones as 0xxxxxxxxx, e-mails lowercased.
//! 2. Block: only records that share a phone, an e-mail or a MinHash band of their name are compared,
//!    so 10,000 records need thousands of comparisons, not 50 million.
//! 3. Score each candidate pair with named reasons; merge above one threshold, ask a person between two.

use czai::ml::Rng;
use czai::text;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct Record {
    pub id: usize,
    pub name: String,
    pub phone: String,
    pub email: String,
    pub address: String,
    /// Which real customer this is (known only because the data is generated).
    pub entity: usize,
}

const LEGAL_FORMS: &[&str] = &[
    "cong", "ty", "cty", "tnhh", "co", "phan", "cp", "mtv", "dntn", "doanh", "nghiep", "tu",
    "nhan", "hkd", "ho", "kinh", "anh", "chi", "a", "c",
];

/// Name words that tell customers apart: folded, without "Công ty TNHH", "Anh", "Chị".
pub fn name_key(name: &str) -> String {
    text::words(name)
        .into_iter()
        .filter(|w| !LEGAL_FORMS.contains(&w.as_str()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Vietnamese mobile numbers as ten digits starting with 0; anything else is dropped.
pub fn phone_key(phone: &str) -> Option<String> {
    let digits: String = phone.chars().filter(char::is_ascii_digit).collect();
    let local = match digits.strip_prefix("84") {
        Some(rest) if digits.len() == 11 => format!("0{rest}"),
        _ => digits,
    };
    (local.len() == 10 && local.starts_with('0')).then_some(local)
}

pub fn email_key(email: &str) -> Option<String> {
    let e = email.trim().to_lowercase();
    (e.contains('@') && e.contains('.')).then_some(e)
}

fn fnv(s: &str, seed: u64) -> u64 {
    let mut h = 0xcbf29ce484222325 ^ seed.wrapping_mul(0x9E3779B97F4A7C15);
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub const BANDS: usize = 16;
pub const MAX_BLOCK: usize = 60;
pub const ROWS: usize = 3;

/// MinHash signature of the name's character trigrams, `BANDS * ROWS` values.
pub fn minhash(name: &str) -> Vec<u64> {
    let grams: HashSet<String> = text::char_ngrams(name, 3).into_iter().collect();
    (0..(BANDS * ROWS) as u64)
        .map(|seed| grams.iter().map(|g| fnv(g, seed)).min().unwrap_or(u64::MAX))
        .collect()
}

/// Pairs (i < j) that share a phone, an e-mail, or one MinHash band.
pub fn candidate_pairs(records: &[Record]) -> HashSet<(usize, usize)> {
    let mut buckets: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, r) in records.iter().enumerate() {
        if let Some(p) = phone_key(&r.phone) {
            buckets.entry(format!("p:{p}")).or_default().push(i);
        }
        if let Some(e) = email_key(&r.email) {
            buckets.entry(format!("e:{e}")).or_default().push(i);
        }
        let sig = minhash(&name_key(&r.name));
        for (b, band) in sig.chunks(ROWS).enumerate() {
            buckets.entry(format!("b{b}:{band:?}")).or_default().push(i);
        }
    }
    let mut pairs = HashSet::new();
    // A block shared by very many records ("Cửa hàng Sao Mai") says little; phones and e-mails still pair them.
    for ids in buckets
        .values()
        .filter(|ids| ids.len() > 1 && ids.len() <= MAX_BLOCK)
    {
        for (k, &a) in ids.iter().enumerate() {
            for &b in &ids[k + 1..] {
                pairs.insert((a.min(b), a.max(b)));
            }
        }
    }
    pairs
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scored {
    pub a: usize,
    pub b: usize,
    pub score: f64,
    pub reasons: Vec<String>,
}

pub const MERGE: f64 = 0.8;
pub const REVIEW: f64 = 0.55;

/// What scoring needs from a record, computed once.
pub struct Features {
    name: String,
    name_grams: HashSet<String>,
    address: HashSet<String>,
    phone: Option<String>,
    email: Option<String>,
}

impl Features {
    pub fn of(r: &Record) -> Self {
        let name = name_key(&r.name);
        Features {
            name_grams: text::char_ngrams(&name, 3).into_iter().collect(),
            name,
            address: text::words(&r.address).into_iter().collect(),
            phone: phone_key(&r.phone),
            email: email_key(&r.email),
        }
    }
}

/// A score in [0, 1] with the reasons behind it.
pub fn score(a: &Record, b: &Record) -> Scored {
    score_features(a.id, &Features::of(a), b.id, &Features::of(b))
}

fn score_features(ida: usize, a: &Features, idb: usize, b: &Features) -> Scored {
    let mut reasons = Vec::new();
    let name = text::jaccard(&a.name_grams, &b.name_grams).max(text::similarity(&a.name, &b.name));
    let address = text::jaccard(&a.address, &b.address);
    let same_phone = a.phone.is_some() && a.phone == b.phone;
    let same_email = a.email.is_some() && a.email == b.email;
    let other_phone = a.phone.is_some() && b.phone.is_some() && !same_phone;

    let mut s = 0.45 * name + 0.15 * address;
    reasons.push(format!("name {:.0}%", name * 100.0));
    if address > 0.0 {
        reasons.push(format!("address {:.0}%", address * 100.0));
    }
    if same_phone {
        s += 0.35;
        reasons.push("same phone".into());
    }
    if same_email {
        s += 0.3;
        reasons.push("same e-mail".into());
    }
    if other_phone && !same_email {
        s -= 0.15;
        reasons.push("different phones".into());
    }
    Scored {
        a: ida,
        b: idb,
        score: s.clamp(0.0, 1.0),
        reasons,
    }
}

pub struct Outcome {
    pub merged: Vec<Scored>,
    pub review: Vec<Scored>,
    pub compared: usize,
    pub clusters: Vec<Vec<usize>>,
}

fn find(parent: &mut [usize], x: usize) -> usize {
    let mut root = x;
    while parent[root] != root {
        root = parent[root];
    }
    let mut x = x;
    while parent[x] != root {
        let next = parent[x];
        parent[x] = root;
        x = next;
    }
    root
}

pub fn deduplicate(records: &[Record]) -> Outcome {
    let pairs = candidate_pairs(records);
    let features: Vec<Features> = records.iter().map(Features::of).collect();
    let mut merged = Vec::new();
    let mut review = Vec::new();
    for &(i, j) in &pairs {
        let s = score_features(records[i].id, &features[i], records[j].id, &features[j]);
        if s.score >= MERGE {
            merged.push(s);
        } else if s.score >= REVIEW {
            review.push(s);
        }
    }
    merged.sort_by(|x, y| {
        y.score
            .total_cmp(&x.score)
            .then((x.a, x.b).cmp(&(y.a, y.b)))
    });
    review.sort_by(|x, y| {
        y.score
            .total_cmp(&x.score)
            .then((x.a, x.b).cmp(&(y.a, y.b)))
    });
    let index: HashMap<usize, usize> = records.iter().enumerate().map(|(i, r)| (r.id, i)).collect();
    let mut parent: Vec<usize> = (0..records.len()).collect();
    for m in &merged {
        let (ra, rb) = (
            find(&mut parent, index[&m.a]),
            find(&mut parent, index[&m.b]),
        );
        parent[ra] = rb;
    }
    let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, record) in records.iter().enumerate() {
        let root = find(&mut parent, i);
        groups.entry(root).or_default().push(record.id);
    }
    let mut clusters: Vec<Vec<usize>> = groups.into_values().filter(|g| g.len() > 1).collect();
    clusters.sort();
    Outcome {
        merged,
        review,
        compared: pairs.len(),
        clusters,
    }
}

// ---- synthetic customers -------------------------------------------------------------------

const SURNAMES: &[&str] = &[
    "Nguyễn", "Trần", "Lê", "Phạm", "Hoàng", "Huỳnh", "Phan", "Vũ", "Võ", "Đặng", "Bùi", "Đỗ",
];
const MIDDLE: &[&str] = &["Văn", "Thị", "Minh", "Hữu", "Ngọc", "Thanh", "Quốc", "Thu"];
const GIVEN: &[&str] = &[
    "An", "Bình", "Châu", "Dũng", "Giang", "Hà", "Hải", "Khánh", "Lan", "Long", "Mai", "Nam",
    "Phúc", "Quân", "Sơn", "Thảo", "Trang", "Tuấn", "Vy", "Yến",
];
const SHOP_WORDS: &[&str] = &[
    "Phát Đạt",
    "Hưng Thịnh",
    "Minh Long",
    "Sao Mai",
    "Tân Tiến",
    "Bình An",
    "Kim Ngân",
    "Thành Công",
    "Đại Phúc",
    "Hoa Sen",
    "Ánh Dương",
    "Trường Sơn",
];
const STREETS: &[&str] = &[
    "Lê Lợi",
    "Trần Hưng Đạo",
    "Nguyễn Trãi",
    "Hai Bà Trưng",
    "Lý Thường Kiệt",
    "Phan Chu Trinh",
    "Điện Biên Phủ",
    "Cách Mạng Tháng Tám",
];
const CITIES: &[&str] = &[
    "Hà Nội",
    "TP. Hồ Chí Minh",
    "Đà Nẵng",
    "Cần Thơ",
    "Hải Phòng",
];

/// Accent removal that keeps capitals ("Nguyễn Văn An" -> "Nguyen Van An"), as people type without a
/// Vietnamese keyboard.
fn strip_accents(s: &str) -> String {
    s.chars()
        .map(|c| {
            let folded = text::fold(&c.to_lowercase().collect::<String>());
            if c.is_uppercase() {
                folded.to_uppercase()
            } else {
                folded
            }
        })
        .collect()
}

fn typo(s: &str, rng: &mut Rng) -> String {
    let mut chars: Vec<char> = s.chars().collect();
    if chars.len() < 6 {
        return s.to_string();
    }
    let i = rng.range(1, chars.len() as i64 - 1) as usize;
    if chars[i].is_alphabetic() && chars[i + 1].is_alphabetic() {
        chars.swap(i, i + 1);
    }
    chars.into_iter().collect()
}

fn phone_variant(local: &str, rng: &mut Rng) -> String {
    match rng.range(0, 4) {
        0 => local.to_string(),
        1 => format!("+84 {} {} {}", &local[1..4], &local[4..7], &local[7..]),
        2 => format!("{}.{}.{}", &local[..4], &local[4..7], &local[7..]),
        _ => format!("84{}", &local[1..]),
    }
}

/// `entities` customers; about `dup_share` of them entered again 1-2 times with variations.
pub fn generate(entities: usize, dup_share: f64, seed: u64) -> Vec<Record> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    for e in 0..entities {
        let business = rng.chance(0.4);
        let name = if business {
            format!(
                "{} {}",
                if rng.chance(0.5) {
                    "Công ty TNHH"
                } else {
                    "Cửa hàng"
                },
                rng.pick(SHOP_WORDS)
            )
        } else {
            format!(
                "{} {} {}",
                rng.pick(SURNAMES),
                rng.pick(MIDDLE),
                rng.pick(GIVEN)
            )
        };
        // Common names repeat on purpose: two different people can share a name.
        let phone = format!("09{:08}", rng.range(0, 100_000_000));
        let slug = text::fold(&name).replace(' ', "");
        let email = if rng.chance(0.6) {
            format!("{}{e}@example.vn", &slug[slug.len().saturating_sub(8)..])
        } else {
            String::new()
        };
        let address = format!(
            "{} {}, {}",
            rng.range(1, 300),
            rng.pick(STREETS),
            rng.pick(CITIES)
        );
        let id = out.len();
        out.push(Record {
            id,
            name: name.clone(),
            phone: phone.clone(),
            email: email.clone(),
            address: address.clone(),
            entity: e,
        });
        if rng.chance(dup_share) {
            for _ in 0..rng.range(1, 3) {
                let mut n = name.clone();
                if rng.chance(0.5) {
                    n = strip_accents(&n);
                }
                if rng.chance(0.3) {
                    n = typo(&n, &mut rng);
                }
                if business && rng.chance(0.4) {
                    n = n
                        .replace("Công ty TNHH", "Cty")
                        .replace("Cong ty TNHH", "CTY TNHH");
                }
                if !business && rng.chance(0.3) {
                    n = format!(
                        "{} {}",
                        if rng.chance(0.5) { "Anh" } else { "Chị" },
                        n.rsplit(' ').next().unwrap_or(&n)
                    );
                }
                let p = if rng.chance(0.15) {
                    String::new()
                } else {
                    phone_variant(&phone, &mut rng)
                };
                let m = if rng.chance(0.5) {
                    email.to_uppercase()
                } else {
                    String::new()
                };
                let a = if rng.chance(0.5) {
                    address.clone()
                } else {
                    strip_accents(&address)
                };
                let id = out.len();
                out.push(Record {
                    id,
                    name: n,
                    phone: p,
                    email: m,
                    address: a,
                    entity: e,
                });
            }
        }
    }
    out
}

/// Pairwise precision and recall of the automatic merges against the known truth.
pub fn evaluate(records: &[Record], outcome: &Outcome) -> (f64, f64, usize) {
    let entity: HashMap<usize, usize> = records.iter().map(|r| (r.id, r.entity)).collect();
    let mut predicted = HashSet::new();
    for c in &outcome.clusters {
        for (k, &a) in c.iter().enumerate() {
            for &b in &c[k + 1..] {
                predicted.insert((a.min(b), a.max(b)));
            }
        }
    }
    let mut by_entity: HashMap<usize, Vec<usize>> = HashMap::new();
    for r in records {
        by_entity.entry(r.entity).or_default().push(r.id);
    }
    let truth: usize = by_entity
        .values()
        .map(|v| v.len() * (v.len() - 1) / 2)
        .sum();
    let right = predicted
        .iter()
        .filter(|(a, b)| entity[a] == entity[b])
        .count();
    let precision = if predicted.is_empty() {
        1.0
    } else {
        right as f64 / predicted.len() as f64
    };
    let recall = if truth == 0 {
        1.0
    } else {
        right as f64 / truth as f64
    };
    (precision, recall, truth)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(id: usize, name: &str, phone: &str, email: &str, address: &str) -> Record {
        Record {
            id,
            name: name.into(),
            phone: phone.into(),
            email: email.into(),
            address: address.into(),
            entity: 0,
        }
    }

    #[test]
    fn normalises_names_and_phones() {
        assert_eq!(name_key("Công ty TNHH Hưng Thịnh"), "hung thinh");
        assert_eq!(name_key("CTY TNHH Hung Thinh"), "hung thinh");
        assert_eq!(phone_key("+84 912 345 678").as_deref(), Some("0912345678"));
        assert_eq!(phone_key("0912.345.678").as_deref(), Some("0912345678"));
        assert_eq!(phone_key("12345"), None);
    }

    #[test]
    fn the_same_customer_typed_differently_is_merged_with_reasons() {
        let a = rec(
            1,
            "Công ty TNHH Hưng Thịnh",
            "0912345678",
            "",
            "12 Lê Lợi, Đà Nẵng",
        );
        let b = rec(
            2,
            "Cty Hung Thinh",
            "+84 912 345 678",
            "",
            "12 Le Loi, Da Nang",
        );
        let s = score(&a, &b);
        assert!(s.score >= MERGE, "{s:?}");
        assert!(s.reasons.contains(&"same phone".to_string()));
    }

    #[test]
    fn two_people_with_the_same_name_are_not_merged() {
        let a = rec(
            1,
            "Nguyễn Văn An",
            "0912345678",
            "",
            "5 Nguyễn Trãi, Hà Nội",
        );
        let b = rec(2, "Nguyễn Văn An", "0987654321", "", "80 Lê Lợi, Cần Thơ");
        assert!(score(&a, &b).score < REVIEW);
    }

    #[test]
    fn blocking_compares_far_fewer_pairs_than_all_of_them() {
        let records = generate(1000, 0.3, 7);
        let n = records.len();
        let pairs = candidate_pairs(&records).len();
        assert!(
            pairs * 20 < n * (n - 1) / 2,
            "{pairs} of {}",
            n * (n - 1) / 2
        );
    }

    #[test]
    fn automatic_merges_are_precise_on_generated_data() {
        for seed in 1..=3 {
            let records = generate(800, 0.3, seed);
            let outcome = deduplicate(&records);
            let (precision, recall, _) = evaluate(&records, &outcome);
            assert!(precision >= 0.97, "seed {seed}: precision {precision}");
            assert!(recall >= 0.7, "seed {seed}: recall {recall}");
        }
    }
}
