//! Watches the data that goes into a model and says when it no longer looks like the data it learned from.
//!
//! The usual rule, "alarm when the stability index passes 0.2", rings for nothing in small weeks and
//! sleeps through slow change in large ones. This monitor measures how much the index moves by chance for
//! exactly this column and this many rows, and rings only above that, at most once in so many quiet years.

use czai::ml::Rng;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Column {
    /// A missing number is `None`.
    Numbers(Vec<Option<f64>>),
    Words(Vec<String>),
}

impl Column {
    pub fn len(&self) -> usize {
        match self {
            Column::Numbers(v) => v.len(),
            Column::Words(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// How the training data was spread: shares per bin.
#[derive(Clone, Debug)]
pub struct Shape {
    pub name: String,
    edges: Vec<f64>,
    words: Vec<String>,
    shares: Vec<f64>,
    /// Rows it has learned from.
    rows: usize,
    median: f64,
    /// Bins for "missing" and "never seen before" come last.
    numeric: bool,
}

const BINS: usize = 10;
const TRIES: usize = 10_000;
/// Smaller changes than this do not matter to a model, however sure we are of them:
/// a tenth of the usual spread, for a column of numbers.
const FLOOR: f64 = 0.01;

fn index(new: &[f64], old: &[f64]) -> f64 {
    let (n, m): (f64, f64) = (new.iter().sum(), old.iter().sum());
    new.iter()
        .zip(old)
        .map(|(a, b)| {
            let (a, b) = (a / n, b / m);
            (a - b) * (a / b).ln()
        })
        .sum()
}

/// How many rows fall into a bin where `expected` are due (Poisson; bell curve when there are many).
fn draw(expected: f64, rng: &mut Rng) -> f64 {
    if expected > 40.0 {
        return rng.normal(expected, expected.sqrt()).round().max(0.0);
    }
    let (end, mut product, mut n) = ((-expected).exp(), rng.f64(), 0.0);
    while product > end {
        product *= rng.f64();
        n += 1.0;
    }
    n
}

impl Shape {
    pub fn learn(name: &str, data: &Column) -> Shape {
        let mut s = Shape {
            name: name.into(),
            edges: vec![],
            words: vec![],
            shares: vec![],
            rows: data.len(),
            median: 0.0,
            numeric: false,
        };
        match data {
            Column::Numbers(v) => {
                let mut sorted: Vec<f64> = v.iter().flatten().copied().collect();
                sorted.sort_by(f64::total_cmp);
                s.numeric = true;
                if !sorted.is_empty() {
                    s.edges = (1..BINS)
                        .map(|i| sorted[(i * sorted.len() / BINS).min(sorted.len() - 1)])
                        .collect();
                    s.edges.dedup();
                    s.median = sorted[sorted.len() / 2];
                }
            }
            Column::Words(v) => {
                let mut count: BTreeMap<&str, usize> = BTreeMap::new();
                for w in v {
                    *count.entry(w).or_default() += 1;
                }
                let mut order: Vec<_> = count.into_iter().collect();
                order.sort_by_key(|(w, n)| (std::cmp::Reverse(*n), *w));
                // Rare words share one bin with those never seen.
                s.words = order
                    .iter()
                    .filter(|(_, n)| n * 100 >= v.len())
                    .take(20)
                    .map(|(w, _)| w.to_string())
                    .collect();
            }
        }
        s.shares = s
            .count(data)
            .iter()
            .map(|n| (*n as f64 + 0.5) / (data.len() as f64 + 0.5 * s.bins() as f64))
            .collect();
        s
    }

    fn bins(&self) -> usize {
        if self.numeric {
            self.edges.len() + 2
        } else {
            self.words.len() + 1
        }
    }

    fn count(&self, data: &Column) -> Vec<usize> {
        let mut out = vec![0; self.bins()];
        match data {
            Column::Numbers(v) => {
                for x in v {
                    let bin = match x {
                        Some(x) => self.edges.iter().filter(|e| *x >= **e).count(),
                        None => self.bins() - 1,
                    };
                    out[bin] += 1;
                }
            }
            Column::Words(v) => {
                for w in v {
                    out[self
                        .words
                        .iter()
                        .position(|k| k == w)
                        .unwrap_or(self.words.len())] += 1;
                }
            }
        }
        out
    }

    /// The population stability index: 0 when the shares are the same.
    pub fn index(&self, data: &Column) -> f64 {
        let new: Vec<f64> = self.count(data).iter().map(|c| *c as f64 + 0.5).collect();
        index(&new, &self.shares)
    }

    /// The index that chance alone passes only once in `1 / rate` weeks of `n` rows.
    ///
    /// Both sides are drawn anew each time: the week, and the old data, which is a sample as well.
    pub fn limit(&self, n: usize, rate: f64, rng: &mut Rng) -> f64 {
        let mut seen: Vec<f64> = (0..TRIES)
            .map(|_| {
                let old: Vec<f64> = self
                    .shares
                    .iter()
                    .map(|s| draw(s * self.rows as f64, rng) + 0.5)
                    .collect();
                let new: Vec<f64> = self
                    .shares
                    .iter()
                    .map(|s| draw(s * n as f64, rng) + 0.5)
                    .collect();
                index(&new, &old)
            })
            .collect();
        seen.sort_by(f64::total_cmp);
        let at = |p: f64| seen[(((1.0 - p) * TRIES as f64) as usize).min(TRIES - 1)];
        // The tail falls off about evenly on a logarithmic scale; go on in a straight line where draws are few.
        let few = 20.0 / TRIES as f64;
        if rate >= few {
            return at(rate);
        }
        at(few) + (at(few) - at(10.0 * few)) * (few / rate).log10()
    }

    /// What changed, in words.
    pub fn explain(&self, data: &Column) -> String {
        let counts = self.count(data);
        let n = data.len().max(1) as f64;
        let share = |i: usize| (counts[i] as f64 / n, self.shares[i]);
        let last = self.bins() - 1;
        let pc = |x: f64| format!("{:.0}%", 100.0 * x);
        let (new, old) = share(last);
        if new > old + 0.02 && new > 1.5 * old {
            return format!(
                "{} {} of rows, before {}",
                if self.numeric {
                    "missing in"
                } else {
                    "unknown value in"
                },
                pc(new),
                pc(old)
            );
        }
        if let Column::Numbers(v) = data {
            let mut sorted: Vec<f64> = v.iter().flatten().copied().collect();
            sorted.sort_by(f64::total_cmp);
            let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
            return format!("middle value {median:.2}, before {:.2}", self.median);
        }
        let i = (0..last)
            .max_by(|a, b| {
                (share(*a).0 - share(*a).1)
                    .abs()
                    .total_cmp(&(share(*b).0 - share(*b).1).abs())
            })
            .unwrap_or(0);
        format!(
            "\"{}\" in {} of rows, before {}",
            self.words[i],
            pc(share(i).0),
            pc(share(i).1)
        )
    }
}

#[derive(Clone, Debug)]
pub struct Alarm {
    pub column: String,
    pub index: f64,
    pub limit: f64,
    pub why: String,
}

pub struct Monitor {
    pub shapes: Vec<Shape>,
    /// Quiet weeks per false alarm that the owner accepts.
    pub quiet_weeks: f64,
    limits: BTreeMap<(usize, usize), f64>,
    rng: Rng,
}

impl Monitor {
    pub fn learn(columns: &[(&str, Column)], quiet_weeks: f64) -> Monitor {
        Monitor {
            shapes: columns.iter().map(|(n, c)| Shape::learn(n, c)).collect(),
            quiet_weeks,
            limits: BTreeMap::new(),
            rng: Rng::new(7),
        }
    }

    /// Checks one week. All columns together ring once in `quiet_weeks` if nothing has changed.
    pub fn check(&mut self, week: &[Column]) -> Vec<Alarm> {
        let rate = 1.0 / (self.quiet_weeks * self.shapes.len() as f64);
        let mut out = Vec::new();
        for (i, (s, c)) in self.shapes.iter().zip(week).enumerate() {
            // Weeks of about the same size share a limit; the smaller size is the stricter one.
            let step = (c.len() / 20).max(1);
            let n = (c.len() / step * step).max(1);
            let limit = *self
                .limits
                .entry((i, n))
                .or_insert_with(|| s.limit(n, rate, &mut self.rng).max(FLOOR));
            let index = s.index(c);
            if index > limit {
                out.push(Alarm {
                    column: s.name.clone(),
                    index,
                    limit,
                    why: s.explain(c),
                });
            }
        }
        out.sort_by(|a, b| (b.index / b.limit).total_cmp(&(a.index / a.limit)));
        out
    }
}

/// Largest distance between two samples' curves, and how often chance makes it as large (Kolmogorov and Smirnov).
pub fn ks(a: &[f64], b: &[f64]) -> (f64, f64) {
    let sorted = |v: &[f64]| {
        let mut v = v.to_vec();
        v.sort_by(f64::total_cmp);
        v
    };
    let (a, b) = (sorted(a), sorted(b));
    let (n, m) = (a.len() as f64, b.len() as f64);
    let d = a
        .iter()
        .chain(&b)
        .map(|x| {
            (a.partition_point(|y| y <= x) as f64 / n - b.partition_point(|y| y <= x) as f64 / m)
                .abs()
        })
        .fold(0.0, f64::max);
    let l = d * (n * m / (n + m)).sqrt();
    let p: f64 = if l < 0.2 {
        1.0
    } else {
        (1..=100)
            .map(|k| 2.0 * (-1f64).powi(k - 1) * (-2.0 * f64::from(k * k) * l * l).exp())
            .sum()
    };
    (d, p.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normal(rng: &mut Rng, n: usize, mean: f64) -> Column {
        Column::Numbers((0..n).map(|_| Some(rng.normal(mean, 1.0))).collect())
    }

    #[test]
    fn quiet_weeks_stay_quiet() {
        let mut rng = Rng::new(1);
        let columns: Vec<(String, Column)> = (0..10)
            .map(|i| (format!("c{i}"), normal(&mut rng, 20_000, 0.0)))
            .collect();
        let named: Vec<(&str, Column)> = columns
            .iter()
            .map(|(n, c)| (n.as_str(), c.clone()))
            .collect();
        let mut m = Monitor::learn(&named, 100.0);
        let alarms = (0..100)
            .filter(|_| {
                !m.check(
                    &(0..10)
                        .map(|_| normal(&mut rng, 150, 0.0))
                        .collect::<Vec<_>>(),
                )
                .is_empty()
            })
            .count();
        assert!(alarms <= 4, "{alarms}");
    }

    #[test]
    fn broken_data_rings_at_once_and_says_why() {
        let mut rng = Rng::new(2);
        let country = |rng: &mut Rng, n: usize, all: &[&str]| {
            Column::Words((0..n).map(|_| rng.pick(all).to_string()).collect())
        };
        let mut m = Monitor::learn(
            &[
                ("amount", normal(&mut rng, 5_000, 50.0)),
                ("country", country(&mut rng, 5_000, &["DE", "FR", "IT"])),
            ],
            100.0,
        );
        // Cents instead of euros.
        let Column::Numbers(v) = normal(&mut rng, 300, 50.0) else {
            unreachable!()
        };
        let cents = Column::Numbers(v.iter().map(|x| x.map(|x| x * 100.0)).collect());
        let ok = country(&mut rng, 300, &["DE", "FR", "IT"]);
        let a = m.check(&[cents, ok.clone()]);
        assert_eq!((a.len(), a[0].column.as_str()), (1, "amount"));
        // A new country, and a column that is empty every fifth time.
        let holes = Column::Numbers(
            v.iter()
                .enumerate()
                .map(|(i, x)| x.filter(|_| i % 5 > 0))
                .collect(),
        );
        let a = m.check(&[holes, country(&mut rng, 300, &["DE", "FR", "IT", "ES"])]);
        assert_eq!(a.len(), 2);
        assert!(
            a.iter().any(|a| a.why.starts_with("missing in 20%"))
                && a.iter().any(|a| a.why.starts_with("unknown value in 2")),
            "{a:?}"
        );
    }

    #[test]
    fn small_weeks_get_a_wider_limit_than_large_ones() {
        let mut rng = Rng::new(3);
        let s = Shape::learn("x", &normal(&mut rng, 10_000, 0.0));
        let (small, large) = (s.limit(60, 0.01, &mut rng), s.limit(6_000, 0.01, &mut rng));
        // The usual limit of 0.2 is too low for sixty rows and too high for six thousand.
        assert!(small > 0.2 && large < 0.02, "{small} {large}");
    }

    #[test]
    fn old_data_is_a_sample_too() {
        let mut rng = Rng::new(4);
        // The same large week against 1,000 or 100,000 old rows.
        let limit = |old: usize, rng: &mut Rng| {
            Shape::learn("x", &normal(rng, old, 0.0)).limit(10_000, 0.01, rng)
        };
        let (few, many) = (limit(1_000, &mut rng), limit(100_000, &mut rng));
        assert!(few > 5.0 * many, "{few} {many}");
    }

    #[test]
    fn the_distance_of_two_samples() {
        let (d, p) = ks(&[1.0, 2.0, 3.0, 4.0], &[3.5, 4.5, 5.5, 6.5]);
        assert!((d - 0.75).abs() < 1e-12 && p > 0.05 && p < 0.5);
        assert_eq!(ks(&[1.0, 2.0], &[1.0, 2.0]).0, 0.0);
    }
}
