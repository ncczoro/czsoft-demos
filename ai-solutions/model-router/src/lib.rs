//! Decides per question whether a small, cheap model will do or a large one is needed.
//!
//! The router learns from questions both models have already answered: it estimates how likely each of
//! them is right, from the words of the question and a few simple marks, and sends a question to the
//! large one where that helps most. It costs no model call. The share of questions that go to the large model is a dial, set from the budget.

use czai::ml::Rng;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Question {
    pub text: String,
    /// Subject, for the split into known and new ones; never shown to the router.
    pub subject: String,
    pub small_right: bool,
    pub large_right: bool,
}

/// Number of word columns. Two words may share one: with a few thousand columns that is rare enough.
const COLUMNS: usize = 1_024;
const MARKS: usize = 8;
/// Chosen on one half of the public answers, measured on the other.
const ROUNDS: usize = 4;
const RATE: f64 = 0.03;
const KEEP_SMALL: f64 = 1e-3;

fn column(word: &str) -> usize {
    // FNV-1a: the same on every machine, unlike the hash of the standard library.
    let h = word.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    });
    (h % COLUMNS as u64) as usize
}

/// Things that make a question hard, whatever its words.
fn marks(text: &str) -> [f64; MARKS] {
    let words = text.split_whitespace().count() as f64;
    let count = |f: fn(char) -> bool| text.chars().filter(|c| f(*c)).count() as f64;
    let letters = count(char::is_alphabetic).max(1.0);
    [
        1.0,
        words.max(1.0).ln() / 5.0,
        (count(|c| c.is_ascii_digit()) / letters).min(1.0) * 3.0,
        (count(|c| "+-*/^=<>()[]{}\\|%$".contains(c)) / letters).min(1.0) * 3.0,
        f64::from(text.contains("```") || text.contains("def ") || text.contains(";\n")),
        text.matches(['?', '\n']).count().min(10) as f64 / 10.0,
        count(char::is_uppercase) / letters,
        text.split_whitespace().map(|w| w.len() as f64).sum::<f64>() / words.max(1.0) / 10.0,
    ]
}

/// Logistic regression on rows that are nearly empty, with a step size per column (AdaGrad).
struct Learner {
    weights: Vec<f64>,
    seen: Vec<f64>,
}

type Row = Vec<(usize, f64)>;

impl Learner {
    fn learn(rows: &[Row], labels: &[bool], rounds: usize, rate: f64, keep_small: f64) -> Self {
        let n = MARKS + COLUMNS;
        let mut l = Learner {
            weights: vec![0.0; n],
            seen: vec![1e-6; n],
        };
        let mut order: Vec<usize> = (0..rows.len()).collect();
        let mut rng = Rng::new(7);
        for _ in 0..rounds {
            rng.shuffle(&mut order);
            for i in &order {
                let wrong_by = l.probability(&rows[*i]) - f64::from(labels[*i]);
                for (c, x) in &rows[*i] {
                    let step = wrong_by * x + keep_small * l.weights[*c];
                    l.seen[*c] += step * step;
                    l.weights[*c] -= rate * step / l.seen[*c].sqrt();
                }
            }
        }
        l
    }

    fn probability(&self, row: &Row) -> f64 {
        let z: f64 = row.iter().map(|(c, x)| self.weights[*c] * x).sum();
        1.0 / (1.0 + (-z).exp())
    }
}

pub struct Router {
    small: Learner,
    large: Learner,
    /// How rare a word is in the training questions.
    weight: HashMap<usize, f64>,
}

fn columns(text: &str) -> Vec<usize> {
    let mut c: Vec<usize> = czai::text::words(text)
        .iter()
        .filter(|w| w.len() > 2 && !w.chars().all(|c| c.is_ascii_digit()))
        .map(|w| column(w))
        .collect();
    c.sort_unstable();
    c.dedup();
    c
}

fn row(weight: &HashMap<usize, f64>, text: &str) -> Row {
    let found = columns(text);
    // Long questions have more words; the length of the row must not depend on that.
    let norm = (found.len() as f64).sqrt().max(1.0);
    let words = found
        .into_iter()
        .filter_map(|c| Some((MARKS + c, weight.get(&c)? / norm)));
    marks(text).into_iter().enumerate().chain(words).collect()
}

impl Router {
    pub fn learn(questions: &[Question]) -> Self {
        let mut seen: HashMap<usize, f64> = HashMap::new();
        for q in questions {
            for c in columns(&q.text) {
                *seen.entry(c).or_default() += 1.0;
            }
        }
        // A word seen once says nothing about the next question.
        seen.retain(|_, k| *k > 1.0);
        let n = questions.len() as f64;
        let weight: HashMap<usize, f64> =
            seen.into_iter().map(|(c, k)| (c, (n / k).ln())).collect();
        let rows: Vec<Row> = questions.iter().map(|q| row(&weight, &q.text)).collect();
        let fit = |f: fn(&Question) -> bool| {
            let labels: Vec<bool> = questions.iter().map(f).collect();
            Learner::learn(&rows, &labels, ROUNDS, RATE, KEEP_SMALL)
        };
        Router {
            small: fit(|q| q.small_right),
            large: fit(|q| q.large_right),
            weight,
        }
    }

    /// Chance that the small model answers rightly.
    pub fn easy(&self, text: &str) -> f64 {
        self.small.probability(&row(&self.weight, text))
    }

    /// What the large model would add. A question too hard for both is not worth its price.
    pub fn gain(&self, text: &str) -> f64 {
        let r = row(&self.weight, text);
        self.large.probability(&r) - self.small.probability(&r)
    }
}

/// Share of right answers if the `share` questions with the highest score go to the large model.
pub fn accuracy(questions: &[Question], scores: &[f64], share: f64) -> f64 {
    let mut order: Vec<usize> = (0..questions.len()).collect();
    order.sort_by(|a, b| scores[*b].total_cmp(&scores[*a]));
    let large = (share * questions.len() as f64).round() as usize;
    let right = order
        .iter()
        .enumerate()
        .filter(|(rank, i)| {
            if *rank < large {
                questions[**i].large_right
            } else {
                questions[**i].small_right
            }
        })
        .count();
    right as f64 / questions.len() as f64
}

/// The smallest share that reaches `wanted`, in steps of one percent.
pub fn share_for(questions: &[Question], scores: &[f64], wanted: f64) -> Option<f64> {
    (0..=100)
        .map(|s| f64::from(s) / 100.0)
        .find(|s| accuracy(questions, scores, *s) >= wanted)
}

/// Invented questions for trying the program without data: sums, definitions, and long case questions,
/// each kind with its own chance of being too hard for the small model.
pub fn generate(n: usize, seed: u64) -> Vec<Question> {
    let mut rng = Rng::new(seed);
    let words = [
        "invoice", "delivery", "customer", "engine", "contract", "battery", "report", "budget",
        "sensor", "tenant",
    ];
    (0..n)
        .map(|_| {
            let kind = rng.range(0, 4);
            let w = |rng: &mut Rng| *rng.pick(&words);
            let (text, subject, small, large) = match kind {
                0 => (format!("What does the word {} mean?", w(&mut rng)), "definitions", 0.96, 0.97),
                1 => (format!("Write a friendly reply to a customer who asks about the {}.", w(&mut rng)), "letters", 0.93, 0.96),
                2 => (
                    format!("Calculate: a {} costs {} euros, minus {}% discount, plus {}% tax, split between {} departments. How much does each pay?", w(&mut rng), rng.range(100, 9_000), rng.range(5, 40), rng.range(7, 25), rng.range(2, 9)),
                    "sums",
                    0.45,
                    0.94,
                ),
                _ => (
                    format!("A {} was sold with a {} under a framework {}. The buyer cancelled after the second partial {} and withheld payment. Which clauses apply, in which order, and what can each side claim?", w(&mut rng), w(&mut rng), w(&mut rng), w(&mut rng)),
                    "cases",
                    0.4,
                    0.85,
                ),
            };
            Question { text, subject: subject.into(), small_right: rng.chance(small), large_right: rng.chance(large) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_router_learns_what_the_small_model_cannot_do() {
        let r = Router::learn(&generate(1_500, 1));
        let sum = "Calculate: a sensor costs 1200 euros, minus 10% discount, plus 19% tax, split between 3 departments. How much does each pay?";
        assert!(r.easy("What does the word budget mean?") > 0.8);
        assert!(r.easy(sum) < 0.6);
    }

    #[test]
    fn routing_beats_chance_on_new_questions() {
        let r = Router::learn(&generate(1_500, 1));
        let test = generate(2_000, 2);
        let scores: Vec<f64> = test.iter().map(|q| r.gain(&q.text)).collect();
        let small = accuracy(&test, &scores, 0.0);
        let large = accuracy(&test, &scores, 1.0);
        let half = accuracy(&test, &scores, 0.5);
        assert!(
            half > (small + large) / 2.0 + 0.05,
            "{small} {half} {large}"
        );
        assert!(share_for(&test, &scores, small).is_some_and(|s| s == 0.0));
    }

    #[test]
    fn the_ends_of_the_dial_are_the_two_models() {
        let q = |s, l| Question {
            text: "x".into(),
            subject: String::new(),
            small_right: s,
            large_right: l,
        };
        let test = [q(true, false), q(false, true), q(false, true)];
        assert_eq!(accuracy(&test, &[0.1, 0.9, 0.5], 0.0), 1.0 / 3.0);
        assert_eq!(accuracy(&test, &[0.1, 0.9, 0.5], 1.0), 2.0 / 3.0);
        assert_eq!(accuracy(&test, &[0.1, 0.9, 0.5], 0.67), 1.0);
    }
}
