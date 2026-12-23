//! Puts the accents back on Vietnamese typed without them (AI solution 47).
//!
//! Customers type "ko nhan dc hang, shop kiem tra giup" on phones without a Vietnamese keyboard.
//! Search, routing and models all work better on "không nhận được hàng". Each unaccented syllable
//! has a handful of accented forms ("hang" → hàng, hạng, hãng, háng…); a trigram language model
//! trained on accented text scores every sequence of forms, and the Viterbi algorithm picks the
//! most likely one in time linear in the length of the sentence. No neural model, no network.

use std::collections::{BTreeMap, HashMap};
use unicode_normalization::UnicodeNormalization;

/// Seven Vietnamese laws (public domain), for general and business vocabulary.
pub const LAWS: &str = include_str!("../data/laws.txt");
/// Vietnamese text from the other demos: messages, policies, templates.
pub const DEMOS: &str = include_str!("../data/corpus.txt");
/// Hand-written test sentences, never used for training.
pub const TEST: &str = include_str!("../data/test.txt");

/// Remove accents and keep case: "Không ĐƯỢC" → "Khong DUOC".
pub fn strip(s: &str) -> String {
    s.nfd()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .map(|c| match c {
            'đ' => 'd',
            'Đ' => 'D',
            other => other,
        })
        .collect()
}

fn key(word: &str) -> String {
    strip(word).to_lowercase()
}

fn has_accents(word: &str) -> bool {
    strip(word) != word
}

/// A piece of text: a word to restore, or anything else (spaces, digits, punctuation) to keep.
#[derive(Clone, Debug, PartialEq)]
enum Piece {
    Word(String),
    Other(String),
}

fn pieces(text: &str) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut word = String::new();
    let mut other = String::new();
    for c in text.chars() {
        if c.is_alphabetic() {
            if !other.is_empty() {
                out.push(Piece::Other(std::mem::take(&mut other)));
            }
            word.push(c);
        } else {
            if !word.is_empty() {
                out.push(Piece::Word(std::mem::take(&mut word)));
            }
            other.push(c);
        }
    }
    if !word.is_empty() {
        out.push(Piece::Word(word));
    }
    if !other.is_empty() {
        out.push(Piece::Other(other));
    }
    out
}

/// Punctuation that ends a phrase: the model does not carry context across it.
fn breaks_phrase(other: &str) -> bool {
    other.chars().any(|c| ".,;:!?()\"\n".contains(c))
}

/// Context tokens: words in lower case, and one token for any number.
const NUM: &str = "<num>";
const START: &str = "<s>";
const END: &str = "</s>";

fn phrases(text: &str) -> Vec<Vec<String>> {
    let mut out = vec![Vec::new()];
    for p in pieces(text) {
        match p {
            Piece::Word(w) => out.last_mut().expect("one").push(w.to_lowercase()),
            Piece::Other(o) => {
                if o.chars().any(|c| c.is_ascii_digit()) {
                    out.last_mut().expect("one").push(NUM.into());
                }
                if breaks_phrase(&o) {
                    out.push(Vec::new());
                }
            }
        }
    }
    out.retain(|p| !p.is_empty());
    out
}

pub struct Model {
    ids: HashMap<String, u32>,
    words: Vec<String>,
    unigram: Vec<u32>,
    bigram: HashMap<(u32, u32), u32>,
    trigram: HashMap<(u32, u32, u32), u32>,
    /// Unaccented key → ids of the accented forms seen in training.
    forms: HashMap<String, Vec<u32>>,
    total: u64,
}

const BACKOFF: f64 = 0.4;

impl Model {
    pub fn train<'a>(texts: impl IntoIterator<Item = &'a str>) -> Self {
        let mut m = Model {
            ids: HashMap::new(),
            words: Vec::new(),
            unigram: Vec::new(),
            bigram: HashMap::new(),
            trigram: HashMap::new(),
            forms: HashMap::new(),
            total: 0,
        };
        let start = m.id(START);
        let end = m.id(END);
        for text in texts {
            for line in text.lines().filter(|l| !l.starts_with('#')) {
                for phrase in phrases(line) {
                    let mut seq = vec![start, start];
                    seq.extend(phrase.iter().map(|w| m.id(w)));
                    seq.push(end);
                    for &w in &seq[2..] {
                        m.unigram[w as usize] += 1;
                        m.total += 1;
                    }
                    for i in 2..seq.len() {
                        *m.bigram.entry((seq[i - 1], seq[i])).or_default() += 1;
                        *m.trigram
                            .entry((seq[i - 2], seq[i - 1], seq[i]))
                            .or_default() += 1;
                    }
                    // The <s> <s> pair counts as context for the first word.
                    *m.bigram.entry((start, start)).or_default() += 1;
                }
            }
        }
        for (i, w) in m.words.iter().enumerate() {
            if !w.starts_with('<') {
                m.forms.entry(key(w)).or_default().push(i as u32);
            }
        }
        m
    }

    fn id(&mut self, w: &str) -> u32 {
        if let Some(&i) = self.ids.get(w) {
            return i;
        }
        let i = self.words.len() as u32;
        self.ids.insert(w.to_string(), i);
        self.words.push(w.to_string());
        self.unigram.push(0);
        i
    }

    pub fn syllables(&self) -> u64 {
        self.total
    }

    /// True when training saw some accented form of this unaccented syllable.
    pub fn knows(&self, word: &str) -> bool {
        self.forms.contains_key(&key(word))
    }

    fn unigram_logp(&self, w: Option<u32>) -> f64 {
        let c = w.map_or(0, |w| self.unigram[w as usize]);
        ((f64::from(c) + 1.0) / (self.total as f64 + self.words.len() as f64)).ln()
    }

    /// Stupid backoff (Brants et al., 2007): good for ranking, cheap to compute.
    fn logp(&self, u: Option<u32>, v: Option<u32>, w: Option<u32>, order: usize) -> f64 {
        let (Some(u), Some(v), Some(w)) = (u, v, w) else {
            return match (v, w) {
                (Some(v), Some(w)) if order >= 2 => self.bigram_logp(v, w),
                _ => self.unigram_logp(w),
            };
        };
        if order >= 3
            && let Some(&c) = self.trigram.get(&(u, v, w))
        {
            let context = self.bigram.get(&(u, v)).copied().unwrap_or(1);
            return (f64::from(c) / f64::from(context)).ln();
        }
        if order >= 2 {
            BACKOFF.ln() + self.bigram_logp(v, w)
        } else {
            self.unigram_logp(Some(w))
        }
    }

    fn bigram_logp(&self, v: u32, w: u32) -> f64 {
        match self.bigram.get(&(v, w)) {
            Some(&c) => (f64::from(c) / f64::from(self.unigram[v as usize].max(1))).ln(),
            None => BACKOFF.ln() + self.unigram_logp(Some(w)),
        }
    }

    /// Restore accents with a model of the given order: 1 picks each syllable's most common form,
    /// 2 and 3 also use the one or two syllables before it.
    pub fn restore(&self, text: &str, order: usize) -> String {
        let items = pieces(text);
        let mut out: Vec<String> = Vec::with_capacity(items.len());
        let mut phrase: Vec<(usize, String)> = Vec::new(); // (index in out, word as typed)
        for item in items {
            match item {
                Piece::Word(w) => {
                    phrase.push((out.len(), w.clone()));
                    out.push(w);
                }
                Piece::Other(o) => {
                    let digits = o.chars().any(|c| c.is_ascii_digit());
                    if digits {
                        phrase.push((usize::MAX, NUM.into()));
                    }
                    if breaks_phrase(&o) {
                        self.decode(&mut out, &phrase, order);
                        phrase.clear();
                    }
                    out.push(o);
                }
            }
        }
        self.decode(&mut out, &phrase, order);
        out.concat()
    }

    /// Candidate forms for a typed word: itself if it already has accents or is unknown.
    fn candidates(&self, typed: &str) -> Vec<(Option<u32>, String)> {
        if typed == NUM {
            return vec![(self.ids.get(NUM).copied(), NUM.into())];
        }
        let lower = typed.to_lowercase();
        if has_accents(typed) {
            return vec![(self.ids.get(&lower).copied(), lower)];
        }
        match self.forms.get(&key(typed)) {
            Some(ids) => ids
                .iter()
                .map(|&i| (Some(i), self.words[i as usize].clone()))
                .collect(),
            None => vec![(None, lower)],
        }
    }

    fn decode(&self, out: &mut [String], phrase: &[(usize, String)], order: usize) {
        if phrase.is_empty() {
            return;
        }
        let start = self.ids.get(START).copied();
        let end = self.ids.get(END).copied();
        let lattice: Vec<Vec<(Option<u32>, String)>> =
            phrase.iter().map(|(_, w)| self.candidates(w)).collect();
        // State: (index of the previous candidate, index of this candidate) → best score and back
        // pointer. Position -1 and -2 are <s>.
        type State = BTreeMap<(usize, usize), (f64, (usize, usize))>;
        let mut layers: Vec<State> = Vec::with_capacity(lattice.len());
        let mut first: State = BTreeMap::new();
        for (j, (id, _)) in lattice[0].iter().enumerate() {
            let s = self.logp(start, start, *id, order);
            first.insert((usize::MAX, j), (s, (usize::MAX, usize::MAX)));
        }
        layers.push(first);
        for t in 1..lattice.len() {
            let mut next: State = BTreeMap::new();
            for (&(i, j), &(score, _)) in &layers[t - 1] {
                let u = if i == usize::MAX {
                    start
                } else {
                    lattice[t - 2][i].0
                };
                let v = lattice[t - 1][j].0;
                for (k, (w, _)) in lattice[t].iter().enumerate() {
                    let s = score + self.logp(u, v, *w, order);
                    let entry = next.entry((j, k)).or_insert((f64::NEG_INFINITY, (i, j)));
                    if s > entry.0 {
                        *entry = (s, (i, j));
                    }
                }
            }
            layers.push(next);
        }
        // Add the end-of-phrase score and walk back.
        let last = lattice.len() - 1;
        let (mut state, _) = layers[last]
            .iter()
            .map(|(&(i, j), &(score, _))| {
                let u = if i == usize::MAX || last == 0 {
                    start
                } else {
                    lattice[last - 1][i].0
                };
                ((i, j), score + self.logp(u, lattice[last][j].0, end, order))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .expect("non-empty lattice");
        let mut chosen = vec![0; lattice.len()];
        for t in (0..lattice.len()).rev() {
            chosen[t] = state.1;
            if t > 0 {
                state = layers[t][&state].1;
            }
        }
        for (t, (pos, typed)) in phrase.iter().enumerate() {
            if *pos != usize::MAX {
                out[*pos] = with_case(&lattice[t][chosen[t]].1, typed);
            }
        }
    }
}

/// Give `form` the capitals of `typed`: "Khong" → "Không", "KHONG" → "KHÔNG".
fn with_case(form: &str, typed: &str) -> String {
    let caps = typed.chars().filter(|c| c.is_uppercase()).count();
    if caps > 1 && caps == typed.chars().filter(|c| c.is_alphabetic()).count() {
        return form.to_uppercase();
    }
    if typed.chars().next().is_some_and(char::is_uppercase) {
        let mut c = form.chars();
        return c.next().map_or(String::new(), |f| {
            f.to_uppercase().collect::<String>() + c.as_str()
        });
    }
    form.to_string()
}

/// Syllables restored exactly, comparing word by word in lower case.
pub fn compare(restored: &str, gold: &str) -> (usize, usize) {
    let words = |s: &str| -> Vec<String> {
        pieces(s)
            .into_iter()
            .filter_map(|p| match p {
                Piece::Word(w) => Some(w.to_lowercase()),
                Piece::Other(_) => None,
            })
            .collect()
    };
    let (r, g) = (words(restored), words(gold));
    if r.len() == g.len() {
        return (r.iter().zip(&g).filter(|(a, b)| a == b).count(), g.len());
    }
    // Different lengths (a model added or dropped words): longest common subsequence.
    let mut row = vec![0usize; g.len() + 1];
    for a in &r {
        let mut diagonal = 0;
        for (j, b) in g.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = if a == b {
                diagonal + 1
            } else {
                row[j + 1].max(row[j])
            };
            diagonal = above;
        }
    }
    (row[g.len()], g.len())
}

/// The test sentences, and the customer messages from message-triage and prompt-eval.
pub fn test_sentences() -> Vec<String> {
    TEST.lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = "Tôi không nhận được hàng.\nKhách hàng không nhận được hóa đơn.\n\
        Sản phẩm còn bảo hành.\nHàng đóng trong bao bì mới.\nGiao hàng trong 2 ngày.";

    #[test]
    fn strip_removes_accents_and_keeps_capitals() {
        assert_eq!(strip("Không ĐƯỢC giao Hàng"), "Khong DUOC giao Hang");
    }

    #[test]
    fn a_trained_model_restores_a_sentence_and_keeps_its_capitals() {
        let m = Model::train([SMALL]);
        assert_eq!(
            m.restore("Toi khong nhan duoc hang", 3),
            "Tôi không nhận được hàng"
        );
        assert_eq!(
            m.restore("KHONG nhan duoc hoa don!", 3),
            "KHÔNG nhận được hóa đơn!"
        );
    }

    #[test]
    fn context_decides_between_forms() {
        let m = Model::train([SMALL]);
        assert_eq!(m.restore("con bao hanh", 3), "còn bảo hành");
        assert_eq!(m.restore("trong bao bi moi", 3), "trong bao bì mới");
    }

    #[test]
    fn numbers_punctuation_unknown_and_accented_words_pass_through() {
        let m = Model::train([SMALL]);
        assert_eq!(
            m.restore("Giao hang trong 2 ngay, xyz.", 3),
            "Giao hàng trong 2 ngày, xyz."
        );
        assert_eq!(m.restore("hàng con bảo hành", 3), "hàng còn bảo hành");
    }

    #[test]
    fn comparison_counts_syllables() {
        assert_eq!(
            compare("không nhận dược hàng", "Không nhận được hàng."),
            (3, 4)
        );
    }
}
