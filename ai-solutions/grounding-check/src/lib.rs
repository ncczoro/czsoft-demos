//! Marks the sentences of an answer that its sources do not support (AI solution 45).
//!
//! A chatbot that answers from documents can still state a wrong number, drop a condition, flip a
//! "không", or add a promise the documents never make. This checks each sentence of an answer
//! against the sources, with no model:
//!
//! 1. every number must appear in the passage the sentence matches (or in the question);
//! 2. every capitalised name must appear somewhere in the sources;
//! 3. most of the sentence's words must be found in one passage;
//! 4. it must not say the opposite of its closest source sentence ("không", "chưa"…);
//! 5. it must keep the conditions of that sentence ("nếu…", "cho đơn từ…", "trong vòng…").

use czai::ml::Rng;
use czai::text::{group_thousands, nfc, parse_number};
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

/// The store policy from the cited-answers demo (AI solution 6).
pub const POLICY: &str = include_str!("../../cited-answers/data/policy.md");

/// Share of a sentence's words that must be found in one passage.
pub const THRESHOLD: f64 = 0.5;

/// Abbreviations that end with a dot but not a sentence: "TP. Hồ Chí Minh".
const ABBREVIATIONS: [&str; 7] = ["TP", "Tp", "Q", "P", "TX", "v.v", "TS"];

/// Wordings that mean the same thing, mapped to one form in both the sources and the answer.
const SAME: [(&str, &str); 14] = [
    ("quý khách", "khách hàng"),
    ("không mất phí", "miễn phí"),
    ("không tính phí", "miễn phí"),
    ("không thu phí", "miễn phí"),
    ("không quá", "tối đa"),
    ("vận chuyển", "giao hàng"),
    ("ti vi", "tivi"),
    ("tv", "tivi"),
    ("điều hòa", "máy lạnh"),
    ("trả lại tiền", "hoàn tiền"),
    ("vnđ", "đồng"),
    ("vnd", "đồng"),
    ("đ", "đồng"),
    ("kĩ", "kỹ"),
];

/// Words that carry no claim of their own, including the ways of addressing the customer.
const STOP: &[&str] = &[
    "và", "hoặc", "của", "các", "những", "là", "thì", "mà", "có", "cho", "với", "trong", "khi",
    "nếu", "được", "bị", "đã", "sẽ", "đang", "này", "đó", "theo", "từ", "đến", "tới", "về", "một",
    "như", "để", "ở", "tại", "vẫn", "cũng", "cả", "vì", "do", "bằng", "qua", "nhé", "nha", "ạ",
    "ơi", "nhưng", "bạn", "mình", "em", "anh", "chị", "the", "a", "an", "of", "to", "and", "or",
    "is", "are", "for", "in",
];

/// Phrases that introduce a sentence without adding to it.
const LEAD_INS: [&str; 6] = [
    "theo chính sách",
    "theo quy định",
    "cửa hàng cho biết",
    "xin lưu ý",
    "lưu ý",
    "ngoài ra",
];

const NEGATORS: [&str; 7] = ["không", "chưa", "chẳng", "đừng", "cấm", "not", "never"];

/// Words that open a condition in a source sentence.
const CONDITION_CUES: &str = r"(?i)\b(?:nếu|khi|cho đơn từ|đơn từ|đơn dưới|trong bán kính|trong vòng|trong nội thành|kỳ hạn|kể từ|tối đa)\b";

/// Tone marks placed one way: "hoá" and "hóa" compare equal.
const TONE: [(&str, &str); 15] = [
    ("oá", "óa"),
    ("oà", "òa"),
    ("oả", "ỏa"),
    ("oã", "õa"),
    ("oạ", "ọa"),
    ("oé", "óe"),
    ("oè", "òe"),
    ("oẻ", "ỏe"),
    ("oẽ", "õe"),
    ("oẹ", "ọe"),
    ("uý", "úy"),
    ("uỳ", "ùy"),
    ("uỷ", "ủy"),
    ("uỹ", "ũy"),
    ("uỵ", "ụy"),
];

fn plain_tokens(text: &str) -> Vec<String> {
    let mut s = nfc(text).to_lowercase();
    for (a, b) in TONE {
        s = s.replace(a, b);
    }
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

static SAME_TOKENS: LazyLock<Vec<(Vec<String>, Vec<String>)>> = LazyLock::new(|| {
    let mut pairs: Vec<_> = SAME
        .iter()
        .map(|(a, b)| (plain_tokens(a), plain_tokens(b)))
        .collect();
    pairs.sort_by_key(|(a, _)| std::cmp::Reverse(a.len()));
    pairs
});

static LEAD_IN_TOKENS: LazyLock<Vec<Vec<String>>> =
    LazyLock::new(|| LEAD_INS.iter().map(|p| plain_tokens(p)).collect());

/// Lower-case words with one spelling each, and the wordings in `SAME` mapped to one form.
pub fn tokens(text: &str) -> Vec<String> {
    let raw = plain_tokens(text);
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    'outer: while i < raw.len() {
        for (from, to) in SAME_TOKENS.iter() {
            if raw[i..].starts_with(from) {
                out.extend(to.iter().cloned());
                i += from.len();
                continue 'outer;
            }
        }
        out.push(raw[i].clone());
        i += 1;
    }
    out
}

/// The words that make a claim: no stop words, negations, numbers or lead-ins.
fn content(tokens: &[String]) -> Vec<String> {
    let mut kept = Vec::new();
    let mut i = 0;
    'outer: while i < tokens.len() {
        for phrase in LEAD_IN_TOKENS.iter() {
            if tokens[i..].starts_with(phrase) {
                i += phrase.len();
                continue 'outer;
            }
        }
        let t = &tokens[i];
        let number = t.chars().all(|c| c.is_ascii_digit());
        if !number && !STOP.contains(&t.as_str()) && !NEGATORS.contains(&t.as_str()) {
            kept.push(t.clone());
        }
        i += 1;
    }
    kept
}

/// Words and adjacent word pairs: Vietnamese words are often two syllables ("bảo hành").
fn terms(content: &[String]) -> HashSet<String> {
    let mut set: HashSet<String> = content.iter().cloned().collect();
    for pair in content.windows(2) {
        set.insert(format!("{} {}", pair[0], pair[1]));
    }
    set
}

fn covered(answer: &HashSet<String>, source: &HashSet<String>) -> f64 {
    if answer.is_empty() {
        return 0.0;
    }
    answer.intersection(source).count() as f64 / answer.len() as f64
}

fn negated(tokens: &[String]) -> bool {
    tokens.iter().any(|t| NEGATORS.contains(&t.as_str()))
}

/// Split on . ! ? and line breaks, keeping "1.500.000" and "TP. Hồ Chí Minh" whole.
pub fn sentences(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut current = String::new();
    let push = |out: &mut Vec<String>, current: &mut String| {
        let t = current.trim();
        if !t.is_empty() {
            out.push(t.to_string());
        }
        current.clear();
    };
    for (i, &c) in chars.iter().enumerate() {
        if c == '\n' {
            push(&mut out, &mut current);
            continue;
        }
        current.push(c);
        if matches!(c, '.' | '!' | '?') && chars.get(i + 1).is_none_or(|n| n.is_whitespace()) {
            let before = current[..current.len() - 1]
                .split_whitespace()
                .last()
                .unwrap_or("");
            if c == '.' && ABBREVIATIONS.contains(&before) {
                continue;
            }
            push(&mut out, &mut current);
        }
    }
    push(&mut out, &mut current);
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct Quantity {
    pub value: f64,
    pub percent: bool,
    /// The digits as written, for messages and for editing in tests.
    pub text: String,
    pub start: usize,
    pub end: usize,
}

static QUANTITY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(\d+(?:[.,]\d+)*)(\s*(?:%|triệu|tr\b|nghìn|ngàn|k\b|tỷ))?").expect("regex")
});

/// Numbers with their scale: "1,5 triệu" is 1500000, "500k" is 500000, "10%" is a percentage.
pub fn quantities(text: &str) -> Vec<Quantity> {
    QUANTITY
        .captures_iter(text)
        .filter_map(|c| {
            let digits = c.get(1)?;
            let mut value = parse_number(digits.as_str())?;
            let unit = c
                .get(2)
                .map(|m| m.as_str().trim().to_lowercase())
                .unwrap_or_default();
            value *= match unit.as_str() {
                "triệu" | "tr" => 1e6,
                "nghìn" | "ngàn" | "k" => 1e3,
                "tỷ" => 1e9,
                _ => 1.0,
            };
            Some(Quantity {
                value,
                percent: unit == "%",
                text: c[0].trim().to_string(),
                start: digits.start(),
                end: digits.end(),
            })
        })
        .collect()
}

fn same_quantity(a: &Quantity, b: &Quantity) -> bool {
    a.percent == b.percent && (a.value - b.value).abs() <= 1e-9 * a.value.abs().max(1.0)
}

/// Runs of capitalised words that do not open the sentence, and words written in capitals:
/// "Đà Nẵng", "TP".
fn names(sentence: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut run: Vec<&str> = Vec::new();
    for (i, raw) in sentence.split_whitespace().enumerate() {
        let w = raw.trim_matches(|c: char| !c.is_alphanumeric());
        let capitals = w.chars().filter(|c| c.is_uppercase()).count();
        let is_name = w
            .chars()
            .next()
            .is_some_and(|f| !f.is_ascii_digit() && ((i > 0 && f.is_uppercase()) || capitals >= 2));
        if is_name {
            run.push(w);
        }
        if (!is_name || raw.ends_with([',', '.', ';', ':'])) && !run.is_empty() {
            out.push(run.join(" "));
            run.clear();
        }
    }
    if !run.is_empty() {
        out.push(run.join(" "));
    }
    out
}

static CLAUSE_BREAK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[,;:]|\s(?:và|nhưng|còn)\s").expect("regex"));

/// The clause of `sentence` that contains byte position `at`.
fn clause_at(sentence: &str, at: usize) -> &str {
    let mut start = 0;
    let mut end = sentence.len();
    for m in CLAUSE_BREAK.find_iter(sentence) {
        if m.end() <= at {
            start = m.end();
        } else if m.start() >= at {
            end = m.start();
            break;
        }
    }
    &sentence[start..end]
}

#[derive(Clone, Debug)]
pub struct Passage {
    pub id: String,
    pub title: String,
    pub body: String,
}

/// Passages at the `## 1.1 Title` headings.
pub fn passages(markdown: &str) -> Vec<Passage> {
    let mut out = Vec::new();
    let mut current: Option<Passage> = None;
    for line in markdown.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            out.extend(current.take());
            let (id, title) = heading.split_once(' ').unwrap_or((heading, ""));
            current = Some(Passage {
                id: id.to_string(),
                title: title.to_string(),
                body: String::new(),
            });
        } else if let Some(p) = current.as_mut()
            && !line.trim().is_empty()
        {
            if !p.body.is_empty() {
                p.body.push(' ');
            }
            p.body.push_str(line.trim());
        }
    }
    out.extend(current);
    out
}

struct Indexed {
    passage: usize,
    text: String,
    terms: HashSet<String>,
    negated: bool,
    numbers: Vec<Quantity>,
}

/// The sources, prepared once.
pub struct Sources {
    pub passages: Vec<Passage>,
    passage_terms: Vec<HashSet<String>>,
    sentences: Vec<Indexed>,
    vocabulary: HashSet<String>,
    cues: Regex,
    /// Share of a sentence's words that must be found in one passage.
    pub threshold: f64,
}

impl Sources {
    /// `context` is text whose names count as known (a document title, the company name).
    pub fn new(passages: Vec<Passage>, context: &str) -> Self {
        let mut vocabulary: HashSet<String> = plain_tokens(context).into_iter().collect();
        for (a, b) in SAME {
            vocabulary.extend(plain_tokens(a));
            vocabulary.extend(plain_tokens(b));
        }
        let mut passage_terms = Vec::new();
        let mut sentences_out = Vec::new();
        for (i, p) in passages.iter().enumerate() {
            let full = format!("{}. {}", p.title, p.body);
            vocabulary.extend(plain_tokens(&full));
            passage_terms.push(terms(&content(&tokens(&full))));
            for s in sentences(&p.body) {
                let t = tokens(&s);
                sentences_out.push(Indexed {
                    passage: i,
                    terms: terms(&content(&t)),
                    negated: negated(&t),
                    numbers: quantities(&s),
                    text: s,
                });
            }
        }
        Sources {
            passages,
            passage_terms,
            sentences: sentences_out,
            vocabulary,
            cues: Regex::new(CONDITION_CUES).expect("regex"),
            threshold: THRESHOLD,
        }
    }

    pub fn policy() -> Self {
        let title = POLICY.lines().next().unwrap_or("").trim_start_matches("# ");
        Sources::new(passages(POLICY), title)
    }

    /// Every sentence of every passage, for building test cases.
    pub fn all_sentences(&self) -> Vec<(String, String)> {
        self.sentences
            .iter()
            .map(|s| (self.passages[s.passage].id.clone(), s.text.clone()))
            .collect()
    }

    /// Condition clauses of a source sentence: from one cue to the next cue or punctuation.
    fn conditions<'a>(&self, sentence: &'a str) -> Vec<&'a str> {
        let starts: Vec<usize> = self.cues.find_iter(sentence).map(|m| m.start()).collect();
        let mut out = Vec::new();
        for (k, &start) in starts.iter().enumerate() {
            let next_cue = starts.get(k + 1).copied().unwrap_or(sentence.len());
            let bytes = sentence.as_bytes();
            let mut end = next_cue;
            for (j, ch) in sentence[start..next_cue].char_indices() {
                let at = start + j;
                let digit_after = bytes.get(at + 1).is_some_and(u8::is_ascii_digit);
                if matches!(ch, ',' | ';') || (ch == '.' && !digit_after) {
                    end = at;
                    break;
                }
            }
            out.push(&sentence[start..end]);
        }
        out
    }

    pub fn check_sentence(&self, sentence: &str, question: &str) -> Verdict {
        let toks = tokens(sentence);
        let words = content(&toks);
        let numbers = quantities(sentence);
        let names = names(sentence);
        if words.len() < 3 && numbers.is_empty() && names.is_empty() {
            return Verdict::NoClaim;
        }
        let answer_terms = terms(&words);
        let scores: Vec<f64> = self
            .passage_terms
            .iter()
            .map(|p| covered(&answer_terms, p))
            .collect();
        let best = (0..scores.len())
            .max_by(|&a, &b| scores[a].total_cmp(&scores[b]))
            .unwrap_or(0);
        let best_id = self.passages[best].id.clone();
        // 1. Numbers: each must be in a source sentence about the same thing as the clause around
        //    it, or in the question.
        let asked = quantities(question);
        for q in &numbers {
            if asked.iter().any(|a| same_quantity(a, q)) {
                continue;
            }
            let mut around = terms(&content(&tokens(clause_at(sentence, q.start))));
            if around.len() < 2 {
                around = answer_terms.clone();
            }
            let fit: Vec<f64> = self
                .sentences
                .iter()
                .map(|s| covered(&around, &s.terms))
                .collect();
            let top = fit.iter().copied().fold(0.0, f64::max);
            let about_this = |i: usize| top > 0.0 && fit[i] >= top - 0.1;
            let has = |i: usize| {
                self.sentences[i]
                    .numbers
                    .iter()
                    .any(|n| same_quantity(n, q))
            };
            if (0..self.sentences.len()).any(|i| about_this(i) && has(i)) {
                continue;
            }
            return match (0..self.sentences.len()).find(|&i| has(i)) {
                Some(i) => Verdict::NumberFromOtherPassage {
                    number: q.text.clone(),
                    passage: self.passages[self.sentences[i].passage].id.clone(),
                },
                None => Verdict::NumberNotInSources(q.text.clone()),
            };
        }
        // 2. Names.
        for name in &names {
            if !plain_tokens(name)
                .iter()
                .all(|t| self.vocabulary.contains(t))
            {
                return Verdict::NameNotInSources(name.clone());
            }
        }
        // 3. Words.
        if scores[best] < self.threshold {
            return Verdict::NotInSources {
                best: best_id,
                score: scores[best],
            };
        }
        // 4. Opposite meaning, against the closest single sentence.
        let closest = self
            .sentences
            .iter()
            .max_by(|a, b| {
                covered(&answer_terms, &a.terms).total_cmp(&covered(&answer_terms, &b.terms))
            })
            .expect("sources have sentences");
        if negated(&toks) != closest.negated {
            return Verdict::Opposite {
                passage: self.passages[closest.passage].id.clone(),
            };
        }
        // 5. Conditions of that sentence must survive.
        for clause in self.conditions(&closest.text) {
            let body = self.cues.replace(clause, "");
            let clause_terms = terms(&content(&tokens(&body)));
            let clause_numbers = quantities(&body);
            let total = clause_terms.len() + clause_numbers.len();
            if total == 0 {
                continue;
            }
            let found = clause_terms.intersection(&answer_terms).count()
                + clause_numbers
                    .iter()
                    .filter(|c| numbers.iter().any(|q| same_quantity(c, q)))
                    .count();
            if (found as f64) < 0.5 * total as f64 {
                return Verdict::DropsCondition {
                    passage: self.passages[closest.passage].id.clone(),
                    condition: clause.trim().to_string(),
                };
            }
        }
        Verdict::Supported {
            passage: best_id,
            score: scores[best],
        }
    }

    pub fn check(&self, answer: &str, question: &str) -> Vec<(String, Verdict)> {
        sentences(answer)
            .into_iter()
            .map(|s| {
                let v = self.check_sentence(&s, question);
                (s, v)
            })
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    Supported {
        passage: String,
        score: f64,
    },
    /// A greeting or a connector with nothing to check.
    NoClaim,
    NumberNotInSources(String),
    NumberFromOtherPassage {
        number: String,
        passage: String,
    },
    NameNotInSources(String),
    NotInSources {
        best: String,
        score: f64,
    },
    Opposite {
        passage: String,
    },
    DropsCondition {
        passage: String,
        condition: String,
    },
}

impl Verdict {
    pub fn flagged(&self) -> bool {
        !matches!(self, Verdict::Supported { .. } | Verdict::NoClaim)
    }

    /// Which check fired, for tallies.
    pub fn check_name(&self) -> &'static str {
        match self {
            Verdict::Supported { .. } => "supported",
            Verdict::NoClaim => "no claim",
            Verdict::NumberNotInSources(_) | Verdict::NumberFromOtherPassage { .. } => "number",
            Verdict::NameNotInSources(_) => "name",
            Verdict::NotInSources { .. } => "words",
            Verdict::Opposite { .. } => "opposite",
            Verdict::DropsCondition { .. } => "condition",
        }
    }

    pub fn explain(&self) -> String {
        match self {
            Verdict::Supported { passage, score } => {
                format!(
                    "supported by §{passage} ({:.0}% of its words)",
                    score * 100.0
                )
            }
            Verdict::NoClaim => "nothing to check".into(),
            Verdict::NumberNotInSources(n) => format!("{n} is not in the sources"),
            Verdict::NumberFromOtherPassage { number, passage } => {
                format!("{number} is in the sources (§{passage}), but not for this")
            }
            Verdict::NameNotInSources(n) => format!("\"{n}\" is not in the sources"),
            Verdict::NotInSources { best, score } => format!(
                "not in the sources (closest §{best} has {:.0}% of its words)",
                score * 100.0
            ),
            Verdict::Opposite { passage } => format!("says the opposite of §{passage}"),
            Verdict::DropsCondition { passage, condition } => {
                format!("leaves out the condition \"{condition}\" (§{passage})")
            }
        }
    }
}

/// The rule many teams start with: supported if half its words appear anywhere in the sources.
pub fn naive_supported(sentence: &str, sources_text: &str) -> bool {
    let source: HashSet<String> = plain_tokens(sources_text).into_iter().collect();
    let words = plain_tokens(sentence);
    if words.is_empty() {
        return true;
    }
    words.iter().filter(|w| source.contains(*w)).count() as f64 / words.len() as f64 >= 0.5
}

// ---------------------------------------------------------------------------------------------
// Test answers, built from the policy's own sentences.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// The policy's sentence, reworded.
    Faithful,
    NumberChanged,
    /// "không" added or removed.
    Negated,
    ConditionDropped,
    /// A product, place or method swapped for another.
    Swapped,
    /// A promise the policy never makes.
    Added,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Faithful,
        Kind::NumberChanged,
        Kind::Negated,
        Kind::ConditionDropped,
        Kind::Swapped,
        Kind::Added,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Faithful => "faithful, reworded",
            Kind::NumberChanged => "number changed",
            Kind::Negated => "\"không\" added or removed",
            Kind::ConditionDropped => "condition left out",
            Kind::Swapped => "product, place or method swapped",
            Kind::Added => "promise not in the policy",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Case {
    pub text: String,
    pub kind: Kind,
    /// Faithful cases reworded with words the checker's synonym list does not know.
    pub unknown_wording: bool,
}

/// Rewordings the checker knows (they are in `SAME`).
const KNOWN_REWORDINGS: [(&str, &str); 7] = [
    ("Khách hàng", "Quý khách"),
    ("miễn phí", "không mất phí"),
    ("tối đa", "không quá"),
    ("giao hàng", "vận chuyển"),
    ("Tivi", "TV"),
    ("máy lạnh", "điều hòa"),
    ("đồng", "đ"),
];

/// Rewordings it does not know.
const UNKNOWN_REWORDINGS: [(&str, &str); 7] = [
    ("sản phẩm", "món hàng"),
    ("trong vòng", "trong thời hạn"),
    ("hoạt động", "mở cửa"),
    ("được hoàn", "được trả lại"),
    ("kỹ thuật viên", "thợ kỹ thuật"),
    ("mỗi ngày", "hằng ngày"),
    ("Phụ kiện", "Đồ phụ kiện"),
];

const PREFIXES: [&str; 3] = ["Theo chính sách, ", "Lưu ý: ", "Cửa hàng cho biết "];

/// Swaps written by hand: (text in a policy sentence, replacement).
pub const SWAPS: [(&str, &str); 10] = [
    ("TP. Hồ Chí Minh và Hà Nội", "Đà Nẵng và Hà Nội"),
    ("qua thẻ tín dụng", "qua ví điện tử"),
    ("máy lạnh, tivi treo tường", "máy lọc nước, tivi treo tường"),
    ("Điện thoại và máy tính bảng", "Laptop và máy tính bảng"),
    (
        "tủ lạnh và máy giặt được bảo hành",
        "tủ lạnh và lò vi sóng được bảo hành",
    ),
    ("hoàn bằng chuyển khoản", "hoàn bằng tiền mặt"),
    ("thẻ cào", "đồng hồ Apple Watch"),
    ("mượn máy dùng tạm", "nhận tiền bồi thường"),
    ("đã sửa chữa ở nơi khác", "đã sửa chữa tại hãng"),
    (
        "qua đúng phương thức khách đã thanh toán",
        "qua phiếu mua hàng của cửa hàng",
    ),
];

/// Promises the policy never makes, written by hand.
pub const ADDED: [&str; 16] = [
    "Cửa hàng nhận đổi trả trực tuyến qua ứng dụng.",
    "Khách hàng thân thiết được bảo hành thêm 6 tháng.",
    "Đơn hàng quốc tế được giao trong 10 ngày.",
    "Cửa hàng có chi nhánh tại Đà Nẵng.",
    "Thanh toán bằng ví điện tử được giảm 5%.",
    "Tổng đài hỗ trợ cả tiếng Anh.",
    "Sản phẩm trưng bày được giảm giá đến 30%.",
    "Máy lạnh được bảo hành 36 tháng.",
    "Khách được mượn máy ngay trong ngày đầu tiên sửa chữa.",
    "Bảo hành tận nhà áp dụng cho mọi sản phẩm.",
    "Phí giao hàng nội tỉnh là 15.000 đồng.",
    "Cửa hàng mở cửa từ 7 giờ sáng.",
    "Hàng đặt trước được hoàn cọc trong 24 giờ.",
    "Lắp đặt máy lọc nước cũng được miễn phí.",
    "Trả góp áp dụng cho cả thẻ ghi nợ.",
    "Phụ kiện mua kèm được giảm 20%.",
];

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn reword(sentence: &str, rng: &mut Rng) -> (String, bool) {
    let mut s = sentence.to_string();
    let mut unknown = false;
    let mut changed = false;
    for (from, to) in KNOWN_REWORDINGS {
        if s.contains(from) && rng.chance(0.6) {
            s = s.replacen(from, to, 1);
            changed = true;
        }
    }
    for (from, to) in UNKNOWN_REWORDINGS {
        if s.contains(from) && rng.chance(0.4) {
            s = s.replacen(from, to, 1);
            changed = true;
            unknown = true;
        }
    }
    if !changed || rng.chance(0.4) {
        s = format!("{}{}", rng.pick(&PREFIXES), lower_first(&s));
    }
    (s, unknown)
}

fn change_number(sentence: &str, rng: &mut Rng) -> Option<String> {
    let numbers = quantities(sentence);
    if numbers.is_empty() {
        return None;
    }
    let q = rng.pick(&numbers).clone();
    let digits = &sentence[q.start..q.end];
    let v = parse_number(digits)? as i64;
    let candidates: Vec<i64> = if v == 0 {
        vec![1, 5]
    } else if v >= 1_000 {
        vec![v * 2, v / 2, v * 3 / 2]
    } else {
        let mut c = vec![v * 2, v + 1];
        if v > 1 {
            c.push(v - 1);
        }
        c
    };
    let new = *rng.pick(&candidates);
    let written = if digits.contains('.') {
        group_thousands(new)
    } else {
        new.to_string()
    };
    Some(format!(
        "{}{}{}",
        &sentence[..q.start],
        written,
        &sentence[q.end..]
    ))
}

fn negate(sentence: &str) -> Option<String> {
    if let Some(rest) = sentence.strip_prefix("Không ") {
        return Some(upper_first(rest));
    }
    if let Some(rest) = sentence.strip_prefix("Miễn phí") {
        return Some(format!("Không miễn phí{rest}"));
    }
    sentence
        .contains(" được ")
        .then(|| sentence.replacen(" được ", " không được ", 1))
}

fn drop_condition(sentence: &str) -> Option<String> {
    if let Some(rest) = sentence.strip_prefix("Nếu ") {
        let (_, after) = rest.split_once(", ")?;
        return Some(upper_first(after));
    }
    for cue in [" nếu ", " khi còn ", " cho đơn từ ", " trong nội thành "] {
        if let Some(i) = sentence.find(cue) {
            return Some(format!("{}.", &sentence[..i]));
        }
    }
    None
}

/// Test sentences of every kind. Rewordings and number changes depend on `seed`.
pub fn cases(sources: &Sources, seed: u64) -> Vec<Case> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    let mut push = |text: String, kind: Kind, unknown_wording: bool| {
        out.push(Case {
            text,
            kind,
            unknown_wording,
        })
    };
    for (_, s) in sources.all_sentences() {
        let mut seen = HashSet::new();
        for _ in 0..3 {
            let (text, unknown) = reword(&s, &mut rng);
            if seen.insert(text.clone()) {
                push(text, Kind::Faithful, unknown);
            }
        }
        if let Some(t) = change_number(&s, &mut rng) {
            push(t, Kind::NumberChanged, false);
        }
        if let Some(t) = negate(&s) {
            push(t, Kind::Negated, false);
        }
        if let Some(t) = drop_condition(&s) {
            push(t, Kind::ConditionDropped, false);
        }
        for (from, to) in SWAPS {
            if s.contains(from) {
                push(s.replacen(from, to, 1), Kind::Swapped, false);
            }
        }
    }
    for a in ADDED {
        push(a.to_string(), Kind::Added, false);
    }
    out
}

/// Hand-written cases with the verdict a careful reader would give: (question, sentence, supported).
pub const HARD: [(&str, &str, bool); 10] = [
    ("", "Bạn có một tuần để đổi trả.", true),
    (
        "",
        "Đổi trả vì không thích sản phẩm sẽ mất phí bằng một phần mười giá trị hóa đơn.",
        true,
    ),
    ("", "Tivi 43 inch được bảo hành tận nhà.", false),
    (
        "",
        "Tổng đài làm việc cả ngày lễ, từ 8 giờ sáng đến 9 giờ tối.",
        true,
    ),
    (
        "Sản phẩm giảm giá 40% có đổi trả được không?",
        "Sản phẩm giảm giá 40% vẫn được đổi trả.",
        true,
    ),
    ("", "Trả góp 0% áp dụng cho mọi đơn hàng.", false),
    ("", "Máy giặt được bảo hành 2 năm.", true),
    ("", "Không đổi trả thẻ cào.", true),
    ("", "Sản phẩm sửa ở nơi khác vẫn được bảo hành.", false),
    (
        "",
        "Tổng đài hoạt động từ 8 giờ đến 21 giờ mỗi ngày, trừ ngày lễ.",
        false,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentences_keep_amounts_and_abbreviations_whole() {
        let s = sentences(
            "Miễn phí cho đơn từ 500.000 đồng. Kỹ thuật viên đến tận nhà ở TP. Hồ Chí Minh. Hết!",
        );
        assert_eq!(s.len(), 3, "{s:?}");
        assert!(s[1].ends_with("Hồ Chí Minh."));
    }

    #[test]
    fn quantities_read_vietnamese_scales() {
        let q = quantities("Đơn từ 3.000.000 đồng, phí 10%, hoặc 1,5 triệu và 500k.");
        let values: Vec<(f64, bool)> = q.iter().map(|q| (q.value, q.percent)).collect();
        assert_eq!(
            values,
            vec![(3e6, false), (10.0, true), (1.5e6, false), (5e5, false)]
        );
    }

    #[test]
    fn faithful_sentences_pass_and_each_kind_of_error_is_caught() {
        let s = Sources::policy();
        let ok = s.check_sentence("Theo chính sách, phụ kiện được bảo hành 6 tháng.", "");
        assert!(
            matches!(ok, Verdict::Supported { ref passage, .. } if passage == "2.1"),
            "{ok:?}"
        );
        let wrong_number = s.check_sentence("Phụ kiện được bảo hành 9 tháng.", "");
        assert_eq!(wrong_number, Verdict::NumberNotInSources("9".into()));
        let borrowed = s.check_sentence("Tiền được hoàn trong 24 ngày làm việc.", "");
        assert!(
            matches!(borrowed, Verdict::NumberFromOtherPassage { ref passage, .. } if passage == "2.1")
        );
        let place = s.check_sentence(
            "Tủ lạnh được kỹ thuật viên đến tận nhà trong nội thành Đà Nẵng, miễn phí.",
            "",
        );
        assert_eq!(place, Verdict::NameNotInSources("Đà Nẵng".into()));
        let moved = s.check_sentence("Phụ kiện được bảo hành 12 tháng.", "");
        assert!(
            matches!(moved, Verdict::NumberFromOtherPassage { .. }),
            "{moved:?}"
        );
        let two_facts = s.check_sentence(
            "Tivi được bảo hành 24 tháng và được kỹ thuật viên đến tận nhà.",
            "",
        );
        assert!(
            !matches!(
                two_facts,
                Verdict::NumberFromOtherPassage { .. } | Verdict::NumberNotInSources(_)
            ),
            "{two_facts:?}"
        );
        let flipped = s.check_sentence("Phụ kiện không được bảo hành 6 tháng.", "");
        assert!(matches!(flipped, Verdict::Opposite { .. }), "{flipped:?}");
        let dropped = s.check_sentence("Trả góp 0% lãi suất qua thẻ tín dụng.", "");
        assert!(
            matches!(dropped, Verdict::DropsCondition { .. }),
            "{dropped:?}"
        );
        let added = s.check_sentence("Cửa hàng nhận đổi trả trực tuyến qua ứng dụng.", "");
        assert!(matches!(added, Verdict::NotInSources { .. }), "{added:?}");
    }

    #[test]
    fn known_rewordings_and_numbers_from_the_question_are_accepted() {
        let s = Sources::policy();
        let v = s.check_sentence("Quý khách được lắp đặt máy lạnh không mất phí.", "");
        assert!(!v.flagged(), "{v:?}");
        let v = s.check_sentence(
            "Sản phẩm giảm giá 40% vẫn được đổi trả.",
            "Hàng giảm 40% có đổi được không?",
        );
        assert!(!matches!(v, Verdict::NumberNotInSources(_)), "{v:?}");
        assert_eq!(s.check_sentence("Cảm ơn bạn!", ""), Verdict::NoClaim);
    }

    #[test]
    fn every_kind_of_case_is_generated() {
        let s = Sources::policy();
        let c = cases(&s, 1);
        for kind in Kind::ALL {
            assert!(c.iter().any(|x| x.kind == kind), "{kind:?}");
        }
        assert_eq!(
            c.iter().filter(|x| x.kind == Kind::Swapped).count(),
            SWAPS.len()
        );
    }
}
