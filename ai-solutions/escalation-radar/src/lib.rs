//! Which open support cases are about to escalate, and why.
//!
//! A logistic regression over nine signals a helpdesk already has (contacts this week, days open,
//! reopenings, missed callbacks, angry words…) gives each open case a probability. Each probability
//! comes with the signals that raised it most, so a team lead sees "3 contacts in 7 days, callback
//! missed" rather than a bare number. Small enough to retrain every night on the last year of cases.

use czai::ml::{LogReg, Rng, Scaler};

pub const SIGNALS: &[&str] = &[
    "contacts in the last 7 days",
    "days open",
    "times reopened",
    "angry words in the last message",
    "shouting (capitals, !!!)",
    "threat to go public or to a lawyer",
    "order value (million đồng)",
    "callback promised and missed",
    "hours to first reply",
];

#[derive(Clone, Debug)]
pub struct Case {
    pub id: String,
    pub signals: [f64; 9],
    /// Known for past cases; for open cases it is what we want to predict.
    pub escalated: bool,
}

/// The rule that decides, with noise, which generated cases escalate. Real data has no such rule;
/// here it tells us the best ranking any model could reach.
pub fn hidden_rule(x: &[f64; 9]) -> f64 {
    -5.2 + 0.55 * x[0]
        + 0.06 * x[1]
        + 0.5 * x[2]
        + 0.35 * x[3]
        + 0.6 * x[4]
        + 1.8 * x[5]
        + 0.04 * x[6]
        + 1.2 * x[7]
        + 0.02 * x[8]
}

/// Past cases; the hidden rule plus noise decides which escalated (about 12%).
pub fn generate(n: usize, seed: u64) -> Vec<Case> {
    let mut rng = Rng::new(seed);
    (0..n)
        .map(|i| {
            let contacts = (rng.normal(1.6, 1.2)).round().clamp(1.0, 9.0);
            let days = rng.range(0, 21) as f64;
            let reopened = if rng.chance(0.18) {
                rng.range(1, 4) as f64
            } else {
                0.0
            };
            let angry = (rng.normal(0.6, 1.0)).round().clamp(0.0, 6.0);
            let shouting = f64::from(u8::from(rng.chance(0.08 + 0.05 * angry)));
            let threat = f64::from(u8::from(rng.chance(0.03 + 0.04 * angry)));
            let value = (rng.normal(1.2, 1.5)).abs().min(40.0);
            let missed = f64::from(u8::from(rng.chance(0.1)));
            let first_reply = rng.range(0, 48) as f64;
            let signals = [
                contacts,
                days,
                reopened,
                angry,
                shouting,
                threat,
                value,
                missed,
                first_reply,
            ];
            let z = hidden_rule(&signals) + rng.normal(0.0, 0.6);
            let escalated = rng.f64() < 1.0 / (1.0 + (-z).exp());
            Case {
                id: format!("HT-{:05}", 10_000 + i),
                signals,
                escalated,
            }
        })
        .collect()
}

pub struct Radar {
    scaler: Scaler,
    model: LogReg,
}

#[derive(Debug)]
pub struct Risk {
    pub probability: f64,
    /// Signals that raised the risk most, strongest first, with their value.
    pub reasons: Vec<(String, f64)>,
}

impl Radar {
    pub fn train(cases: &[Case]) -> Self {
        let rows: Vec<Vec<f64>> = cases.iter().map(|c| c.signals.to_vec()).collect();
        let scaler = Scaler::fit(&rows);
        let scaled: Vec<Vec<f64>> = rows.iter().map(|r| scaler.apply(r)).collect();
        let labels: Vec<bool> = cases.iter().map(|c| c.escalated).collect();
        Radar {
            model: LogReg::fit(&scaled, &labels, 400, 0.3, 0.001),
            scaler,
        }
    }

    pub fn risk(&self, case: &Case) -> Risk {
        let row = self.scaler.apply(&case.signals);
        let probability = self.model.probability(&row);
        let mut reasons: Vec<(usize, f64)> = self
            .model
            .contributions(&row)
            .into_iter()
            .enumerate()
            .filter(|(_, c)| *c > 0.25)
            .collect();
        reasons.sort_by(|a, b| b.1.total_cmp(&a.1));
        Risk {
            probability,
            reasons: reasons
                .into_iter()
                .take(3)
                .map(|(i, _)| (SIGNALS[i].to_string(), case.signals[i]))
                .collect(),
        }
    }

    /// Weight per signal on the standardised scale: how much one standard deviation moves the odds.
    pub fn weights(&self) -> Vec<(String, f64)> {
        SIGNALS
            .iter()
            .zip(&self.model.weights)
            .map(|(s, w)| (s.to_string(), *w))
            .collect()
    }
}

/// The rule many teams use: a threat, or four contacts or more.
pub fn simple_rule(c: &Case) -> bool {
    c.signals[5] > 0.0 || c.signals[0] >= 4.0
}

/// Of the `share` of cases ranked riskiest, how many really escalated (precision), and what share
/// of all escalations they contain (recall).
pub fn top_share(scores: &[f64], labels: &[bool], share: f64) -> (f64, f64) {
    let mut order: Vec<usize> = (0..scores.len()).collect();
    order.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]));
    let k = ((scores.len() as f64) * share).round() as usize;
    let hits = order[..k].iter().filter(|&&i| labels[i]).count();
    let total = labels.iter().filter(|l| **l).count().max(1);
    (hits as f64 / k.max(1) as f64, hits as f64 / total as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::ml::auc;

    #[test]
    fn ranks_escalations_about_as_well_as_the_hidden_rule() {
        let radar = Radar::train(&generate(3000, 1));
        let test = generate(1000, 2);
        let labels: Vec<bool> = test.iter().map(|c| c.escalated).collect();
        let scores: Vec<f64> = test.iter().map(|c| radar.risk(c).probability).collect();
        let best: Vec<f64> = test.iter().map(|c| hidden_rule(&c.signals)).collect();
        let (model, ceiling) = (auc(&scores, &labels), auc(&best, &labels));
        assert!(
            model > 0.7 && model >= ceiling - 0.02,
            "model {model:.3}, ceiling {ceiling:.3}"
        );
    }

    #[test]
    fn a_threat_and_a_missed_callback_are_named_as_reasons() {
        let history = generate(3000, 1);
        let base = history.iter().filter(|c| c.escalated).count() as f64 / history.len() as f64;
        let radar = Radar::train(&history);
        let case = Case {
            id: "HT-1".into(),
            signals: [2.0, 3.0, 0.0, 2.0, 0.0, 1.0, 1.0, 1.0, 4.0],
            escalated: false,
        };
        let risk = radar.risk(&case);
        let names: Vec<&str> = risk.reasons.iter().map(|(n, _)| n.as_str()).collect();
        assert!(
            names.contains(&"threat to go public or to a lawyer"),
            "{names:?}"
        );
        assert!(names.contains(&"callback promised and missed"), "{names:?}");
        assert!(
            risk.probability > 2.0 * base,
            "{} vs base {base}",
            risk.probability
        );
    }

    #[test]
    fn the_top_tenth_catches_more_than_the_simple_rule_at_the_same_size() {
        let radar = Radar::train(&generate(3000, 1));
        let test = generate(1000, 2);
        let labels: Vec<bool> = test.iter().map(|c| c.escalated).collect();
        let flagged = test.iter().filter(|c| simple_rule(c)).count();
        let rule_hits = test
            .iter()
            .filter(|c| simple_rule(c) && c.escalated)
            .count();
        let scores: Vec<f64> = test.iter().map(|c| radar.risk(c).probability).collect();
        let (precision, _) = top_share(&scores, &labels, flagged as f64 / test.len() as f64);
        assert!(
            precision >= rule_hits as f64 / flagged as f64,
            "model {precision} vs rule {}",
            rule_hits as f64 / flagged as f64
        );
    }
}
