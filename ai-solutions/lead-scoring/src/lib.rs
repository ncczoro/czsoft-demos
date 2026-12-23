//! Lead scoring as a points scorecard, learnt from past deals.
//!
//! A logistic regression is fitted on one-hot attributes of past leads (source, company size, role,
//! industry, engagement). Its weights become whole points per attribute, like a credit scorecard:
//! a salesperson can add up any lead's score on paper and see exactly why it is high or low.

use czai::ml::{LogReg, Rng};

/// Attribute groups and their values. The first value of each group is the reference (0 points).
pub const ATTRIBUTES: &[(&str, &[&str])] = &[
    (
        "Source",
        &[
            "Facebook ad",
            "Website form",
            "Referral",
            "Trade fair",
            "Cold list",
        ],
    ),
    (
        "Company size",
        &["1-9 staff", "10-49 staff", "50-199 staff", "200+ staff"],
    ),
    ("Role", &["Staff", "Manager", "Owner / director"]),
    (
        "Industry",
        &["Retail", "Manufacturing", "Logistics", "Education", "Other"],
    ),
    ("Pages viewed", &["0-1", "2-5", "6+"]),
    ("Replied to first e-mail", &["No", "Yes"]),
    ("Asked for a price", &["No", "Yes"]),
];

#[derive(Clone, Debug)]
pub struct Lead {
    pub id: String,
    /// Index of the value chosen in each attribute group.
    pub values: Vec<usize>,
    pub won: bool,
}

/// One column per non-reference value.
pub fn one_hot(values: &[usize]) -> Vec<f64> {
    let mut row = Vec::new();
    for (g, (_, options)) in ATTRIBUTES.iter().enumerate() {
        for v in 1..options.len() {
            row.push(if values[g] == v { 1.0 } else { 0.0 });
        }
    }
    row
}

/// Hidden effect of each value on the log-odds of winning (generator only).
const EFFECTS: &[&[f64]] = &[
    &[0.0, 0.5, 1.4, 0.8, -0.6],
    &[0.0, 0.4, 0.9, 0.7],
    &[0.0, 0.6, 1.2],
    &[0.0, 0.5, 0.6, -0.4, 0.0],
    &[0.0, 0.5, 1.0],
    &[0.0, 1.1],
    &[0.0, 1.3],
];

/// Past leads; about one in ten was won.
pub fn generate(n: usize, seed: u64) -> Vec<Lead> {
    let mut rng = Rng::new(seed);
    (0..n)
        .map(|i| {
            let values: Vec<usize> = ATTRIBUTES
                .iter()
                .map(|(_, o)| rng.range(0, o.len() as i64) as usize)
                .collect();
            let z = -5.6
                + values
                    .iter()
                    .enumerate()
                    .map(|(g, &v)| EFFECTS[g][v])
                    .sum::<f64>()
                + rng.normal(0.0, 0.5);
            Lead {
                id: format!("L-{:05}", 20_000 + i),
                won: rng.f64() < 1.0 / (1.0 + (-z).exp()),
                values,
            }
        })
        .collect()
}

pub struct Scorecard {
    /// Points for each value, per group (reference value = 0).
    pub points: Vec<Vec<i64>>,
    pub base: i64,
    model: LogReg,
}

/// Points per unit of log-odds: 20 points double the odds (the usual scorecard scaling).
pub const POINTS_TO_DOUBLE: f64 = 20.0;

impl Scorecard {
    pub fn learn(leads: &[Lead]) -> Self {
        let rows: Vec<Vec<f64>> = leads.iter().map(|l| one_hot(&l.values)).collect();
        let labels: Vec<bool> = leads.iter().map(|l| l.won).collect();
        let model = LogReg::fit(&rows, &labels, 1500, 0.5, 0.002);
        let factor = POINTS_TO_DOUBLE / std::f64::consts::LN_2;
        let mut points = Vec::new();
        let mut k = 0;
        for (_, options) in ATTRIBUTES {
            let mut group = vec![0];
            for _ in 1..options.len() {
                group.push((model.weights[k] * factor).round() as i64);
                k += 1;
            }
            points.push(group);
        }
        // Base points make an average lead score about 100.
        let base = 100
            - (leads
                .iter()
                .map(|l| {
                    l.values
                        .iter()
                        .enumerate()
                        .map(|(g, &v)| points[g][v])
                        .sum::<i64>()
                })
                .sum::<i64>()
                / leads.len().max(1) as i64);
        Scorecard {
            points,
            base,
            model,
        }
    }

    /// The score and its parts: (attribute, value, points).
    pub fn score(&self, values: &[usize]) -> (i64, Vec<(&'static str, &'static str, i64)>) {
        let parts: Vec<(&'static str, &'static str, i64)> = ATTRIBUTES
            .iter()
            .enumerate()
            .map(|(g, (name, options))| (*name, options[values[g]], self.points[g][values[g]]))
            .collect();
        (self.base + parts.iter().map(|p| p.2).sum::<i64>(), parts)
    }

    /// The model's probability, for checking that rounding to points lost little.
    pub fn probability(&self, values: &[usize]) -> f64 {
        self.model.probability(&one_hot(values))
    }
}

/// Win rate per score band, for the table sales actually uses.
pub fn bands(card: &Scorecard, leads: &[Lead], edges: &[i64]) -> Vec<(String, usize, usize)> {
    let mut out: Vec<(String, usize, usize)> = Vec::new();
    let mut lower = i64::MIN;
    for &edge in edges.iter().chain(std::iter::once(&i64::MAX)) {
        let in_band: Vec<&Lead> = leads
            .iter()
            .filter(|l| (lower..edge).contains(&card.score(&l.values).0))
            .collect();
        let label = match (lower, edge) {
            (i64::MIN, e) => format!("below {e}"),
            (l, i64::MAX) => format!("{l} and above"),
            (l, e) => format!("{l}-{}", e - 1),
        };
        out.push((
            label,
            in_band.len(),
            in_band.iter().filter(|l| l.won).count(),
        ));
        lower = edge;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::ml::auc;

    #[test]
    fn a_score_is_the_sum_of_its_points() {
        let card = Scorecard::learn(&generate(4000, 1));
        let lead = [2, 3, 2, 1, 2, 1, 1];
        let (score, parts) = card.score(&lead);
        assert_eq!(score, card.base + parts.iter().map(|p| p.2).sum::<i64>());
        assert_eq!(parts[0].1, "Referral");
    }

    #[test]
    fn learnt_points_follow_the_hidden_effects() {
        let card = Scorecard::learn(&generate(6000, 2));
        // Referral beats a cold list; asking for a price is worth many points.
        assert!(card.points[0][2] > card.points[0][4] + 20);
        assert!(card.points[6][1] >= 20, "{:?}", card.points[6]);
    }

    #[test]
    fn rounding_to_points_keeps_the_ranking() {
        let card = Scorecard::learn(&generate(4000, 1));
        let test = generate(2000, 3);
        let labels: Vec<bool> = test.iter().map(|l| l.won).collect();
        let points: Vec<f64> = test
            .iter()
            .map(|l| card.score(&l.values).0 as f64)
            .collect();
        let probs: Vec<f64> = test.iter().map(|l| card.probability(&l.values)).collect();
        assert!(auc(&points, &labels) > 0.75);
        assert!((auc(&points, &labels) - auc(&probs, &labels)).abs() < 0.01);
    }
}
