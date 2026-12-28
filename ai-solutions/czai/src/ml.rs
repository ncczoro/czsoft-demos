//! Classical machine learning in a few hundred lines: a seeded random generator, logistic
//! regression, multinomial Naive Bayes, k-means and the usual metrics.
//!
//! These are the methods behind most of the demos that need no AI model. They are small enough to
//! read in one sitting; at scale the same models come from linfa or smartcore.

use std::collections::HashMap;

/// A seeded xorshift64* generator, so every run and every test gives the same numbers.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in [0, 1).
    pub fn f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform integer in [low, high).
    pub fn range(&mut self, low: i64, high: i64) -> i64 {
        low + (self.next_u64() % (high - low) as u64) as i64
    }

    pub fn chance(&mut self, p: f64) -> bool {
        self.f64() < p
    }

    /// Normal distribution (Box–Muller).
    pub fn normal(&mut self, mean: f64, sd: f64) -> f64 {
        let u1 = self.f64().max(1e-12);
        let u2 = self.f64();
        mean + sd * (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.range(0, items.len() as i64) as usize]
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.range(0, i as i64 + 1) as usize;
            items.swap(i, j);
        }
    }
}

/// Indices split into (train, test).
pub fn split(n: usize, test_share: f64, rng: &mut Rng) -> (Vec<usize>, Vec<usize>) {
    let mut idx: Vec<usize> = (0..n).collect();
    rng.shuffle(&mut idx);
    let n_test = (n as f64 * test_share).round() as usize;
    let test = idx[..n_test].to_vec();
    let train = idx[n_test..].to_vec();
    (train, test)
}

/// Scales each feature to mean 0 and standard deviation 1, using training data only.
#[derive(Clone, Debug)]
pub struct Scaler {
    pub mean: Vec<f64>,
    pub sd: Vec<f64>,
}

impl Scaler {
    pub fn fit(rows: &[Vec<f64>]) -> Self {
        let d = rows.first().map_or(0, Vec::len);
        let n = rows.len().max(1) as f64;
        let mut mean = vec![0.0; d];
        for row in rows {
            for (m, x) in mean.iter_mut().zip(row) {
                *m += x / n;
            }
        }
        let mut sd = vec![0.0; d];
        for row in rows {
            for ((s, x), m) in sd.iter_mut().zip(row).zip(&mean) {
                *s += (x - m).powi(2) / n;
            }
        }
        let sd = sd
            .into_iter()
            .map(|v| if v > 0.0 { v.sqrt() } else { 1.0 })
            .collect();
        Scaler { mean, sd }
    }

    pub fn apply(&self, row: &[f64]) -> Vec<f64> {
        row.iter()
            .zip(&self.mean)
            .zip(&self.sd)
            .map(|((x, m), s)| (x - m) / s)
            .collect()
    }
}

/// Binary logistic regression trained by batch gradient descent with L2 regularisation.
#[derive(Clone, Debug)]
pub struct LogReg {
    pub weights: Vec<f64>,
    pub bias: f64,
}

fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z).exp())
}

impl LogReg {
    pub fn fit(rows: &[Vec<f64>], labels: &[bool], epochs: usize, rate: f64, l2: f64) -> Self {
        let d = rows.first().map_or(0, Vec::len);
        let n = rows.len().max(1) as f64;
        let mut model = LogReg {
            weights: vec![0.0; d],
            bias: 0.0,
        };
        for _ in 0..epochs {
            let mut grad = vec![0.0; d];
            let mut grad_b = 0.0;
            for (row, &label) in rows.iter().zip(labels) {
                let err = model.probability(row) - f64::from(u8::from(label));
                for (g, x) in grad.iter_mut().zip(row) {
                    *g += err * x / n;
                }
                grad_b += err / n;
            }
            for (w, g) in model.weights.iter_mut().zip(&grad) {
                *w -= rate * (g + l2 * *w);
            }
            model.bias -= rate * grad_b;
        }
        model
    }

    pub fn probability(&self, row: &[f64]) -> f64 {
        sigmoid(
            self.bias
                + self
                    .weights
                    .iter()
                    .zip(row)
                    .map(|(w, x)| w * x)
                    .sum::<f64>(),
        )
    }

    /// Each feature's push on the log-odds for this row: the "reasons" behind a score.
    pub fn contributions(&self, row: &[f64]) -> Vec<f64> {
        self.weights.iter().zip(row).map(|(w, x)| w * x).collect()
    }
}

/// Multinomial Naive Bayes over tokens, with add-one smoothing.
#[derive(Clone, Debug)]
pub struct NaiveBayes {
    pub classes: Vec<String>,
    log_prior: Vec<f64>,
    log_likelihood: HashMap<String, Vec<f64>>,
    log_unknown: Vec<f64>,
}

impl NaiveBayes {
    pub fn fit(examples: &[(Vec<String>, String)]) -> Self {
        let mut classes: Vec<String> = examples.iter().map(|(_, c)| c.clone()).collect();
        classes.sort();
        classes.dedup();
        let k = classes.len();
        let mut doc_counts = vec![0.0; k];
        let mut word_counts: HashMap<String, Vec<f64>> = HashMap::new();
        let mut totals = vec![0.0; k];
        for (tokens, class) in examples {
            let c = classes.iter().position(|x| x == class).unwrap_or(0);
            doc_counts[c] += 1.0;
            for token in tokens {
                word_counts
                    .entry(token.clone())
                    .or_insert_with(|| vec![0.0; k])[c] += 1.0;
                totals[c] += 1.0;
            }
        }
        let vocab = word_counts.len() as f64;
        let n = examples.len() as f64;
        let log_prior = doc_counts.iter().map(|d| (d / n).ln()).collect();
        let log_unknown: Vec<f64> = totals.iter().map(|t| (1.0 / (t + vocab)).ln()).collect();
        let log_likelihood = word_counts
            .into_iter()
            .map(|(w, counts)| {
                let lp = counts
                    .iter()
                    .zip(&totals)
                    .map(|(c, t)| ((c + 1.0) / (t + vocab)).ln())
                    .collect();
                (w, lp)
            })
            .collect();
        NaiveBayes {
            classes,
            log_prior,
            log_likelihood,
            log_unknown,
        }
    }

    /// Classes with probabilities, most likely first. Unknown words are ignored.
    pub fn predict(&self, tokens: &[String]) -> Vec<(String, f64)> {
        let mut scores = self.log_prior.clone();
        for token in tokens {
            if let Some(lp) = self.log_likelihood.get(token) {
                for (s, l) in scores.iter_mut().zip(lp) {
                    *s += l;
                }
            }
        }
        let _ = &self.log_unknown;
        let max = scores.iter().copied().fold(f64::MIN, f64::max);
        let exp: Vec<f64> = scores.iter().map(|s| (s - max).exp()).collect();
        let total: f64 = exp.iter().sum();
        let mut out: Vec<(String, f64)> = self
            .classes
            .iter()
            .cloned()
            .zip(exp.iter().map(|e| e / total))
            .collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1));
        out
    }

    /// Words that most favour `class` over the others, for explanations.
    pub fn top_words(&self, class: &str, n: usize) -> Vec<String> {
        let Some(c) = self.classes.iter().position(|x| x == class) else {
            return vec![];
        };
        let mut words: Vec<(&String, f64)> = self
            .log_likelihood
            .iter()
            .map(|(w, lp)| {
                let others = lp
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != c)
                    .map(|(_, v)| *v)
                    .fold(f64::MIN, f64::max);
                (w, lp[c] - others)
            })
            .collect();
        words.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
        words.into_iter().take(n).map(|(w, _)| w.clone()).collect()
    }
}

/// k-means with k-means++ seeding. Returns (cluster of each point, centroids).
pub fn kmeans(
    points: &[Vec<f64>],
    k: usize,
    iterations: usize,
    rng: &mut Rng,
) -> (Vec<usize>, Vec<Vec<f64>>) {
    assert!(k > 0 && points.len() >= k, "need at least k points");
    let dist = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>();
    let mut centroids = vec![points[rng.range(0, points.len() as i64) as usize].clone()];
    while centroids.len() < k {
        let d: Vec<f64> = points
            .iter()
            .map(|p| {
                centroids
                    .iter()
                    .map(|c| dist(p, c))
                    .fold(f64::MAX, f64::min)
            })
            .collect();
        let total: f64 = d.iter().sum();
        let mut target = rng.f64() * total;
        let mut chosen = points.len() - 1;
        for (i, di) in d.iter().enumerate() {
            if target <= *di {
                chosen = i;
                break;
            }
            target -= di;
        }
        centroids.push(points[chosen].clone());
    }
    let mut assign = vec![0; points.len()];
    for _ in 0..iterations {
        let mut changed = false;
        for (i, p) in points.iter().enumerate() {
            let best = (0..k)
                .min_by(|&a, &b| dist(p, &centroids[a]).total_cmp(&dist(p, &centroids[b])))
                .unwrap_or(0);
            if assign[i] != best {
                assign[i] = best;
                changed = true;
            }
        }
        let dim = points[0].len();
        let mut sums = vec![vec![0.0; dim]; k];
        let mut counts = vec![0usize; k];
        for (p, &a) in points.iter().zip(&assign) {
            counts[a] += 1;
            for (s, x) in sums[a].iter_mut().zip(p) {
                *s += x;
            }
        }
        for c in 0..k {
            if counts[c] > 0 {
                centroids[c] = sums[c].iter().map(|s| s / counts[c] as f64).collect();
            }
        }
        if !changed {
            break;
        }
    }
    (assign, centroids)
}

/// Mean silhouette score in [-1, 1]: how well each point sits in its own cluster.
pub fn silhouette(points: &[Vec<f64>], assign: &[usize], k: usize) -> f64 {
    let dist = |a: &[f64], b: &[f64]| {
        a.iter()
            .zip(b)
            .map(|(x, y)| (x - y).powi(2))
            .sum::<f64>()
            .sqrt()
    };
    let mut total = 0.0;
    for (i, p) in points.iter().enumerate() {
        let mut sums = vec![0.0; k];
        let mut counts = vec![0usize; k];
        for (j, q) in points.iter().enumerate() {
            if i != j {
                sums[assign[j]] += dist(p, q);
                counts[assign[j]] += 1;
            }
        }
        let own = assign[i];
        if counts[own] == 0 {
            continue;
        }
        let a = sums[own] / counts[own] as f64;
        let b = (0..k)
            .filter(|&c| c != own && counts[c] > 0)
            .map(|c| sums[c] / counts[c] as f64)
            .fold(f64::MAX, f64::min);
        if b < f64::MAX {
            total += (b - a) / a.max(b);
        }
    }
    total / points.len() as f64
}

/// Counts for a binary decision.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Confusion {
    pub tp: usize,
    pub fp: usize,
    pub tn: usize,
    pub fn_: usize,
}

impl Confusion {
    pub fn add(&mut self, predicted: bool, actual: bool) {
        match (predicted, actual) {
            (true, true) => self.tp += 1,
            (true, false) => self.fp += 1,
            (false, false) => self.tn += 1,
            (false, true) => self.fn_ += 1,
        }
    }

    pub fn precision(&self) -> f64 {
        ratio(self.tp, self.tp + self.fp)
    }

    pub fn recall(&self) -> f64 {
        ratio(self.tp, self.tp + self.fn_)
    }

    pub fn f1(&self) -> f64 {
        let (p, r) = (self.precision(), self.recall());
        if p + r == 0.0 {
            0.0
        } else {
            2.0 * p * r / (p + r)
        }
    }

    pub fn accuracy(&self) -> f64 {
        ratio(self.tp + self.tn, self.tp + self.tn + self.fp + self.fn_)
    }
}

pub fn ratio(a: usize, b: usize) -> f64 {
    if b == 0 { 0.0 } else { a as f64 / b as f64 }
}

/// Area under the ROC curve: the chance a random positive scores above a random negative.
pub fn auc(scores: &[f64], labels: &[bool]) -> f64 {
    let mut pairs: Vec<(f64, bool)> = scores.iter().copied().zip(labels.iter().copied()).collect();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut rank_sum, mut positives) = (0.0, 0.0);
    let mut i = 0;
    while i < pairs.len() {
        let mut j = i;
        while j < pairs.len() && pairs[j].0 == pairs[i].0 {
            j += 1;
        }
        let avg_rank = (i + j + 1) as f64 / 2.0;
        for pair in &pairs[i..j] {
            if pair.1 {
                rank_sum += avg_rank;
                positives += 1.0;
            }
        }
        i = j;
    }
    let negatives = pairs.len() as f64 - positives;
    if positives == 0.0 || negatives == 0.0 {
        return 0.5;
    }
    (rank_sum - positives * (positives + 1.0) / 2.0) / (positives * negatives)
}

/// Mean absolute percentage error, skipping zero actuals.
pub fn mape(actual: &[f64], forecast: &[f64]) -> f64 {
    let errors: Vec<f64> = actual
        .iter()
        .zip(forecast)
        .filter(|(a, _)| **a != 0.0)
        .map(|(a, f)| ((a - f) / a).abs())
        .collect();
    if errors.is_empty() {
        0.0
    } else {
        errors.iter().sum::<f64>() / errors.len() as f64
    }
}

pub fn mae(actual: &[f64], forecast: &[f64]) -> f64 {
    let n = actual.len().max(1) as f64;
    actual
        .iter()
        .zip(forecast)
        .map(|(a, f)| (a - f).abs())
        .sum::<f64>()
        / n
}

/// Ordinary least squares with standard errors. Give an all-ones column for the intercept.
#[derive(Clone, Debug)]
pub struct Ols {
    pub coefficients: Vec<f64>,
    pub errors: Vec<f64>,
    /// Standard deviation of what the model does not explain.
    pub residual: f64,
    pub r2: f64,
}

impl Ols {
    /// `None` when there are too few rows, or when a column is a combination of others.
    pub fn fit(rows: &[Vec<f64>], y: &[f64]) -> Option<Self> {
        let (n, k) = (rows.len(), rows.first()?.len());
        if n <= k {
            return None;
        }
        let mut a = vec![vec![0.0; k]; k];
        let mut b = vec![0.0; k];
        for (row, y) in rows.iter().zip(y) {
            for i in 0..k {
                b[i] += row[i] * y;
                for j in 0..k {
                    a[i][j] += row[i] * row[j];
                }
            }
        }
        let inverse = invert(a)?;
        let coefficients: Vec<f64> = inverse
            .iter()
            .map(|r| r.iter().zip(&b).map(|(x, y)| x * y).sum())
            .collect();
        let fitted =
            |row: &Vec<f64>| -> f64 { row.iter().zip(&coefficients).map(|(x, c)| x * c).sum() };
        let sse: f64 = rows
            .iter()
            .zip(y)
            .map(|(r, y)| (y - fitted(r)).powi(2))
            .sum();
        let mean = y.iter().sum::<f64>() / n as f64;
        let sst: f64 = y.iter().map(|y| (y - mean).powi(2)).sum();
        let variance = sse / (n - k) as f64;
        Some(Ols {
            errors: (0..k)
                .map(|i| (variance * inverse[i][i]).max(0.0).sqrt())
                .collect(),
            residual: variance.sqrt(),
            r2: if sst > 0.0 { 1.0 - sse / sst } else { 0.0 },
            coefficients,
        })
    }

    pub fn predict(&self, row: &[f64]) -> f64 {
        row.iter().zip(&self.coefficients).map(|(x, c)| x * c).sum()
    }
}

/// Gauss-Jordan with row exchange; `None` when the matrix has no usable inverse.
fn invert(mut a: Vec<Vec<f64>>) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let scale: Vec<f64> = (0..n).map(|i| a[i][i].abs().max(1e-300)).collect();
    let mut inverse: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect())
        .collect();
    for c in 0..n {
        let pivot = (c..n).max_by(|x, y| a[*x][c].abs().total_cmp(&a[*y][c].abs()))?;
        if a[pivot][c].abs() < scale[c] * 1e-10 {
            return None;
        }
        a.swap(c, pivot);
        inverse.swap(c, pivot);
        let p = a[c][c];
        for j in 0..n {
            a[c][j] /= p;
            inverse[c][j] /= p;
        }
        for r in 0..n {
            let factor = a[r][c];
            if r != c && factor != 0.0 {
                for j in 0..n {
                    a[r][j] -= factor * a[c][j];
                    inverse[r][j] -= factor * inverse[c][j];
                }
            }
        }
    }
    Some(inverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_repeatable() {
        let (mut a, mut b) = (Rng::new(7), Rng::new(7));
        assert_eq!(
            (0..5).map(|_| a.next_u64()).collect::<Vec<_>>(),
            (0..5).map(|_| b.next_u64()).collect::<Vec<_>>()
        );
        let mean = (0..10_000).map(|_| a.normal(10.0, 2.0)).sum::<f64>() / 10_000.0;
        assert!((mean - 10.0).abs() < 0.1);
    }

    #[test]
    fn logistic_regression_learns_a_simple_rule() {
        let mut rng = Rng::new(1);
        let rows: Vec<Vec<f64>> = (0..400)
            .map(|_| vec![rng.normal(0.0, 1.0), rng.normal(0.0, 1.0)])
            .collect();
        let labels: Vec<bool> = rows.iter().map(|r| r[0] - 0.5 * r[1] > 0.0).collect();
        let model = LogReg::fit(&rows, &labels, 300, 0.5, 0.0);
        let scores: Vec<f64> = rows.iter().map(|r| model.probability(r)).collect();
        assert!(auc(&scores, &labels) > 0.98);
        assert!(model.weights[0] > 0.0 && model.weights[1] < 0.0);
    }

    #[test]
    fn naive_bayes_separates_topics() {
        let ex = |s: &str, c: &str| (crate::text::words(s), c.to_string());
        let model = NaiveBayes::fit(&[
            ex("giao hàng chậm quá", "delivery"),
            ex("bao giờ giao hàng", "delivery"),
            ex("hoàn tiền cho tôi", "refund"),
            ex("tôi muốn trả hàng hoàn tiền", "refund"),
        ]);
        assert_eq!(
            model.predict(&crate::text::words("khi nao giao"))[0].0,
            "delivery"
        );
        assert_eq!(
            model.predict(&crate::text::words("hoan tien"))[0].0,
            "refund"
        );
        assert!(model.top_words("refund", 3).contains(&"hoan".to_string()));
    }

    #[test]
    fn kmeans_finds_two_groups() {
        let mut rng = Rng::new(3);
        let mut points = Vec::new();
        for _ in 0..30 {
            points.push(vec![rng.normal(0.0, 0.3), rng.normal(0.0, 0.3)]);
            points.push(vec![rng.normal(5.0, 0.3), rng.normal(5.0, 0.3)]);
        }
        let (assign, _) = kmeans(&points, 2, 50, &mut rng);
        assert!(assign.chunks(2).all(|pair| pair[0] != pair[1]));
        assert!(silhouette(&points, &assign, 2) > 0.8);
    }

    #[test]
    fn metrics() {
        let mut c = Confusion::default();
        for (p, a) in [(true, true), (true, false), (false, true), (false, false)] {
            c.add(p, a);
        }
        assert_eq!((c.precision(), c.recall(), c.accuracy()), (0.5, 0.5, 0.5));
        assert_eq!(auc(&[0.1, 0.9], &[false, true]), 1.0);
        assert!((mape(&[100.0, 200.0], &[110.0, 180.0]) - 0.1).abs() < 1e-9);
    }

    #[test]
    fn least_squares_finds_the_coefficients_and_their_errors() {
        let mut rng = Rng::new(5);
        let rows: Vec<Vec<f64>> = (0..500)
            .map(|_| vec![1.0, rng.normal(0.0, 1.0), rng.normal(0.0, 10.0)])
            .collect();
        let y: Vec<f64> = rows
            .iter()
            .map(|r| 3.0 + 2.0 * r[1] - 0.5 * r[2] + rng.normal(0.0, 1.0))
            .collect();
        let fit = Ols::fit(&rows, &y).unwrap();
        for (c, truth) in fit.coefficients.iter().zip([3.0, 2.0, -0.5]) {
            assert!((c - truth).abs() < 0.15, "{:?}", fit.coefficients);
        }
        assert!((fit.errors[1] - 0.045).abs() < 0.01, "{:?}", fit.errors);
        assert!((fit.residual - 1.0).abs() < 0.1 && fit.r2 > 0.9);
        // The same column twice has no single answer.
        let twice: Vec<Vec<f64>> = rows.iter().map(|r| vec![1.0, r[1], r[1]]).collect();
        assert!(Ols::fit(&twice, &y).is_none());
        assert!(Ols::fit(&rows[..3], &y[..3]).is_none());
    }
}
