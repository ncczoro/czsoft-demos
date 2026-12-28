//! Makes a table that behaves like the real one and contains none of its people.
//!
//! Developers and suppliers need data to work with; the real table must not leave the house. The program
//! learns how each column is spread and how the columns move together, and draws new rows from that. Then
//! it tries to break its own work: are the new rows closer to people it has seen than to people it has not?

use czai::ml::Rng;
use czai::stats::{normal_cdf, normal_quantile};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Number(f64),
    Word(String),
}

#[derive(Clone, Debug)]
pub struct Table {
    pub names: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
}

/// A value that fewer people than this share could give somebody away.
pub const FEW: usize = 10;
const POINTS: usize = 200;

/// How one column is spread.
#[derive(Clone, Debug)]
enum Spread {
    /// Values at evenly spaced shares of the people; the ends are averages, not the richest and the poorest.
    Numbers { at: Vec<f64>, whole: bool },
    /// Words with the share of people up to and including each.
    Words(Vec<(String, f64)>),
}

impl Spread {
    fn learn(cells: &[&Cell]) -> Spread {
        let mut numbers: Vec<f64> = cells
            .iter()
            .filter_map(|c| {
                if let Cell::Number(x) = c {
                    Some(*x)
                } else {
                    None
                }
            })
            .collect();
        if numbers.len() == cells.len() {
            numbers.sort_by(f64::total_cmp);
            let n = numbers.len();
            let k = FEW.min(n);
            let (low, high) = (
                numbers[..k].iter().sum::<f64>() / k as f64,
                numbers[n - k..].iter().sum::<f64>() / k as f64,
            );
            let at = (0..=POINTS)
                .map(|i| numbers[i * (n - 1) / POINTS].clamp(low, high))
                .collect();
            return Spread::Numbers {
                at,
                whole: numbers.iter().all(|x| x.fract() == 0.0),
            };
        }
        let mut count: BTreeMap<String, usize> = BTreeMap::new();
        for c in cells {
            let w = match c {
                Cell::Word(w) => w.clone(),
                Cell::Number(x) => x.to_string(),
            };
            *count.entry(w).or_default() += 1;
        }
        let rare: usize = count.values().filter(|n| **n < FEW).sum();
        count.retain(|_, n| *n >= FEW);
        if rare > 0 {
            *count.entry("other".into()).or_default() += rare;
        }
        let mut order: Vec<_> = count.into_iter().collect();
        order.sort_by_key(|(w, n)| (std::cmp::Reverse(*n), w.clone()));
        let mut sum = 0;
        Spread::Words(
            order
                .into_iter()
                .map(|(w, n)| {
                    sum += n;
                    (w, sum as f64 / cells.len() as f64)
                })
                .collect(),
        )
    }

    /// Where a value stands among all, as a share from 0 to 1; equal values get the middle of theirs.
    fn place(&self, c: &Cell) -> f64 {
        match self {
            Spread::Numbers { at, .. } => {
                let Cell::Number(x) = c else { return 0.5 };
                let (a, b) = (
                    at.partition_point(|v| v < x),
                    at.partition_point(|v| v <= x),
                );
                ((a + b) as f64 / 2.0 / at.len() as f64).clamp(0.002, 0.998)
            }
            Spread::Words(list) => {
                let w = match c {
                    Cell::Word(w) => w.as_str(),
                    Cell::Number(_) => "other",
                };
                let i = list
                    .iter()
                    .position(|(k, _)| k == w)
                    .unwrap_or(list.iter().position(|(k, _)| k == "other").unwrap_or(0));
                let from = if i == 0 { 0.0 } else { list[i - 1].1 };
                (from + list[i].1) / 2.0
            }
        }
    }

    fn value(&self, share: f64) -> Cell {
        match self {
            Spread::Numbers { at, whole } => {
                let x = share * POINTS as f64;
                let i = (x as usize).min(POINTS - 1);
                let v = at[i] + (at[i + 1] - at[i]) * (x - i as f64);
                Cell::Number(if *whole { v.round() } else { v })
            }
            Spread::Words(list) => Cell::Word(
                list.iter()
                    .find(|(_, s)| share <= *s)
                    .or(list.last())
                    .map(|(w, _)| w.clone())
                    .unwrap_or_default(),
            ),
        }
    }
}

/// People with the same value in the column that matters most are learned together.
struct Part {
    share: f64,
    fixed: Option<(usize, Cell)>,
    spreads: Vec<Spread>,
    /// Lower triangle of the matrix that makes independent draws move together.
    links: Vec<Vec<f64>>,
}

pub struct Generator {
    names: Vec<String>,
    parts: Vec<Part>,
}

fn cholesky(m: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = m.len();
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let sum: f64 = (0..j).map(|k| l[i][k] * l[j][k]).sum();
            l[i][j] = if i == j {
                (m[i][i] - sum).max(1e-6).sqrt()
            } else {
                (m[i][j] - sum) / l[j][j]
            };
        }
    }
    l
}

impl Part {
    fn learn(rows: &[&Vec<Cell>], share: f64, fixed: Option<(usize, Cell)>) -> Part {
        let columns = rows[0].len();
        let spreads: Vec<Spread> = (0..columns)
            .map(|c| Spread::learn(&rows.iter().map(|r| &r[c]).collect::<Vec<_>>()))
            .collect();
        // Each value becomes its place on a bell curve; there, "move together" is one number per pair.
        let scores: Vec<Vec<f64>> = (0..columns)
            .map(|c| {
                let mut s: Vec<f64> = rows
                    .iter()
                    .map(|r| normal_quantile(spreads[c].place(&r[c])))
                    .collect();
                let mean = s.iter().sum::<f64>() / s.len() as f64;
                let size = (s.iter().map(|x| (x - mean).powi(2)).sum::<f64>())
                    .sqrt()
                    .max(1e-9);
                s.iter_mut().for_each(|x| *x = (*x - mean) / size);
                s
            })
            .collect();
        let together: Vec<Vec<f64>> = (0..columns)
            .map(|a| {
                (0..columns)
                    .map(|b| {
                        if a == b {
                            1.0
                        } else {
                            0.99 * scores[a]
                                .iter()
                                .zip(&scores[b])
                                .map(|(x, y)| x * y)
                                .sum::<f64>()
                        }
                    })
                    .collect()
            })
            .collect();
        Part {
            share,
            fixed,
            spreads,
            links: cholesky(&together),
        }
    }

    fn row(&self, rng: &mut Rng) -> Vec<Cell> {
        let z: Vec<f64> = self.spreads.iter().map(|_| rng.normal(0.0, 1.0)).collect();
        let mut row: Vec<Cell> = self
            .spreads
            .iter()
            .zip(&self.links)
            .map(|(s, l)| s.value(normal_cdf(l.iter().zip(&z).map(|(a, b)| a * b).sum())))
            .collect();
        if let Some((c, v)) = &self.fixed {
            row[*c] = v.clone();
        }
        row
    }
}

impl Generator {
    /// `target`: the column a model will have to predict; its groups are learned one by one.
    pub fn learn(t: &Table, target: Option<usize>) -> Generator {
        let mut groups: BTreeMap<String, Vec<&Vec<Cell>>> = BTreeMap::new();
        for r in &t.rows {
            let key = match target.map(|c| &r[c]) {
                Some(Cell::Word(w)) => w.clone(),
                Some(Cell::Number(x)) => x.to_string(),
                None => String::new(),
            };
            groups.entry(key).or_default().push(r);
        }
        let parts = groups
            .into_values()
            // Too few people for a pattern of their own.
            .filter(|g| g.len() >= 5 * FEW)
            .map(|g| {
                Part::learn(
                    &g,
                    g.len() as f64 / t.rows.len() as f64,
                    target.map(|c| (c, g[0][c].clone())),
                )
            })
            .collect();
        Generator {
            names: t.names.clone(),
            parts,
        }
    }

    /// `rule`: what must hold in every row, such as "leaves after joining". Others are drawn again.
    pub fn make(&self, n: usize, rng: &mut Rng, rule: &dyn Fn(&[Cell]) -> bool) -> Table {
        let all: f64 = self.parts.iter().map(|p| p.share).sum();
        let mut rows = Vec::with_capacity(n);
        let mut tries = 0;
        while rows.len() < n && tries < 50 * n {
            tries += 1;
            let mut x = rng.f64() * all;
            let part = self.parts.iter().find(|p| {
                x -= p.share;
                x <= 0.0
            });
            let row = part.unwrap_or(&self.parts[0]).row(rng);
            if rule(&row) {
                rows.push(row);
            }
        }
        Table {
            names: self.names.clone(),
            rows,
        }
    }
}

/// How far apart two people are: numbers on the scale of their column, words the same or not.
pub struct Ruler {
    size: Vec<f64>,
}

impl Ruler {
    pub fn learn(t: &Table) -> Ruler {
        let size = (0..t.names.len())
            .map(|c| {
                let v: Vec<f64> = t
                    .rows
                    .iter()
                    .filter_map(|r| {
                        if let Cell::Number(x) = r[c] {
                            Some(x)
                        } else {
                            None
                        }
                    })
                    .collect();
                czai::stats::std_dev(&v).max(1e-9)
            })
            .collect();
        Ruler { size }
    }

    pub fn distance(&self, a: &[Cell], b: &[Cell]) -> f64 {
        a.iter()
            .zip(b)
            .zip(&self.size)
            .map(|((a, b), s)| match (a, b) {
                (Cell::Number(a), Cell::Number(b)) => ((a - b).abs() / s).min(1.0),
                (a, b) => f64::from(u8::from(a != b)),
            })
            .sum()
    }

    fn nearest(&self, a: &[Cell], rows: &[Vec<Cell>]) -> f64 {
        rows.iter()
            .map(|b| self.distance(a, b))
            .fold(f64::INFINITY, f64::min)
    }

    /// Compares the made rows with people learned from and with as many the program has never seen.
    pub fn leak(&self, made: &Table, seen: &[Vec<Cell>], unseen: &[Vec<Cell>]) -> Leak {
        let mut out = Leak {
            closer: 0.0,
            same_as_seen: 0,
            same_as_unseen: 0,
        };
        for r in &made.rows {
            let (a, b) = (self.nearest(r, seen), self.nearest(r, unseen));
            out.closer += if a < b {
                1.0
            } else if a == b {
                0.5
            } else {
                0.0
            };
            out.same_as_seen += usize::from(a == 0.0);
            out.same_as_unseen += usize::from(b == 0.0);
        }
        out.closer /= made.rows.len() as f64;
        out
    }
}

pub struct Leak {
    /// Share of rows closer to somebody seen than to anybody unseen. Half means that no trace is left.
    pub closer: f64,
    /// Rows that equal a person seen, or one never seen. Chance makes both about equal.
    pub same_as_seen: usize,
    pub same_as_unseen: usize,
}

/// Comma-separated with a header; a column is numeric when every value is.
pub fn from_csv(text: &str) -> Table {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let names: Vec<String> = lines
        .next()
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();
    let raw: Vec<Vec<&str>> = lines
        .map(|l| l.split(',').map(str::trim).collect::<Vec<_>>())
        .filter(|r| r.len() == names.len())
        .collect();
    let numeric: Vec<bool> = (0..names.len())
        .map(|c| raw.iter().all(|r| r[c].parse::<f64>().is_ok()))
        .collect();
    let rows = raw
        .iter()
        .map(|r| {
            r.iter()
                .zip(&numeric)
                .map(|(s, n)| {
                    if *n {
                        Cell::Number(s.parse().unwrap_or(0.0))
                    } else {
                        Cell::Word(s.to_string())
                    }
                })
                .collect()
        })
        .collect();
    Table { names, rows }
}

pub fn to_csv(t: &Table) -> String {
    let mut out = t.names.join(",");
    for r in &t.rows {
        out.push('\n');
        out.push_str(
            &r.iter()
                .map(|c| match c {
                    Cell::Number(x) => format!("{}", (x * 100.0).round() / 100.0),
                    Cell::Word(w) => w.clone(),
                })
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    out
}

/// Invented customers of a gym: older ones stay longer, those who come seldom leave.
pub fn customers(n: usize, rng: &mut Rng) -> Table {
    let names = ["age", "city", "plan", "months", "visits", "paid", "left"]
        .map(String::from)
        .to_vec();
    let rows = (0..n)
        .map(|_| {
            let age = (18.0 + 50.0 * rng.f64().powf(1.4)).round();
            let city =
                ["Porto", "Porto", "Porto", "Leeds", "Leeds", "Graz"][rng.range(0, 6) as usize];
            let plan = if rng.chance(0.3 + (age - 18.0) / 120.0) {
                "year"
            } else {
                "month"
            };
            let months = (1.0 + 30.0 * rng.f64() * (0.5 + age / 80.0)).round();
            let visits = (rng.normal(7.0, 3.0) - if plan == "year" { 1.0 } else { 0.0 })
                .clamp(0.0, 25.0)
                .round();
            let paid = months * if plan == "year" { 29.0 } else { 39.0 };
            let score =
                1.6 - 0.45 * visits - 0.03 * (age - 40.0) + if plan == "month" { 1.0 } else { 0.0 };
            let left = rng.chance(1.0 / (1.0 + (-score).exp()));
            vec![
                Cell::Number(age),
                Cell::Word(city.into()),
                Cell::Word(plan.into()),
                Cell::Number(months),
                Cell::Number(visits),
                Cell::Number(paid),
                Cell::Word(if left { "yes" } else { "no" }.into()),
            ]
        })
        .collect();
    Table { names, rows }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(c: &Cell) -> f64 {
        if let Cell::Number(x) = c {
            *x
        } else {
            f64::NAN
        }
    }

    #[test]
    fn made_rows_look_like_the_real_ones() {
        let real = customers(4_000, &mut Rng::new(1));
        let made = Generator::learn(&real, Some(6)).make(4_000, &mut Rng::new(2), &|_| true);
        let mean = |t: &Table, c: usize| {
            t.rows.iter().map(|r| number(&r[c])).sum::<f64>() / t.rows.len() as f64
        };
        for c in [0, 3, 4, 5] {
            let (a, b) = (mean(&real, c), mean(&made, c));
            assert!((a - b).abs() / a < 0.04, "column {c}: {a} {b}");
        }
        // What belongs together stays together: long customers have paid more.
        let paid = |t: &Table, long: bool| {
            let v: Vec<f64> = t
                .rows
                .iter()
                .filter(|r| (number(&r[3]) > 15.0) == long)
                .map(|r| number(&r[5]))
                .collect();
            v.iter().sum::<f64>() / v.len() as f64
        };
        assert!(paid(&made, true) > 2.2 * paid(&made, false));
    }

    #[test]
    fn nobody_who_stands_out_appears() {
        let mut real = customers(2_000, &mut Rng::new(3));
        real.rows[7][1] = Cell::Word("Reykjavik".into());
        real.rows[7][5] = Cell::Number(1_000_000.0);
        let made = Generator::learn(&real, None).make(20_000, &mut Rng::new(4), &|_| true);
        assert!(
            made.rows
                .iter()
                .all(|r| r[1] != Cell::Word("Reykjavik".into()))
        );
        assert!(made.rows.iter().all(|r| number(&r[5]) < 200_000.0));
    }

    #[test]
    fn the_leak_test_catches_copies_with_a_little_noise() {
        let all = customers(1_600, &mut Rng::new(5));
        let (seen, unseen) = all.rows.split_at(800);
        let real = Table {
            names: all.names.clone(),
            rows: seen.to_vec(),
        };
        let ruler = Ruler::learn(&all);
        let made = Generator::learn(&real, Some(6)).make(800, &mut Rng::new(6), &|_| true);
        let honest = ruler.leak(&made, seen, unseen).closer;
        let mut noisy = real.clone();
        for r in &mut noisy.rows {
            r[5] = Cell::Number(number(&r[5]) + 1.0);
        }
        let copied = ruler.leak(&noisy, seen, unseen).closer;
        assert!(honest < 0.56 && copied > 0.95, "{honest} {copied}");
    }

    #[test]
    fn rules_hold_in_every_row() {
        let real = customers(1_000, &mut Rng::new(7));
        let rule = |r: &[Cell]| number(&r[5]) >= 20.0 * number(&r[3]);
        let made = Generator::learn(&real, None).make(500, &mut Rng::new(8), &rule);
        assert!(made.rows.len() == 500 && made.rows.iter().all(|r| rule(r)));
    }
}
