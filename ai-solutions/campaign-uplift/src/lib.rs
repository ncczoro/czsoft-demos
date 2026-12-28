//! Chooses whom to send an offer: the customers it changes, not the ones who would buy anyway.
//!
//! A model that predicts who buys puts loyal customers first, and they get a discount for something
//! they were going to do. This one learns from a past campaign in which some customers were left out
//! at random, and ranks people by the difference the offer makes.

use czai::ml::{LogReg, Rng, Scaler};
use czai::stats::{mean, std_dev, two_sided_p};

pub const FEATURES: [&str; 6] = [
    "orders last year",
    "days since last order",
    "opens emails",
    "used a discount before",
    "years as customer",
    "complained recently",
];

#[derive(Clone, Debug)]
pub struct Customer {
    pub features: Vec<f64>,
    /// Got the offer in the test campaign.
    pub offered: bool,
    pub bought: bool,
    /// Chance of buying without and with the offer; known only because the data is generated.
    pub truth: [f64; 2],
}

/// A test campaign. `random` is false when marketing picked the customers it liked best.
pub fn campaign(n: usize, random: bool, rng: &mut Rng) -> Vec<Customer> {
    (0..n)
        .map(|_| {
            let orders = (-(1.0 - rng.f64()).ln() * 4.0).min(30.0);
            let days = (-(1.0 - rng.f64()).ln() * 90.0).min(720.0);
            let opens = rng.f64();
            let discount = f64::from(u8::from(rng.chance(0.4)));
            let years = rng.f64() * 8.0;
            let complained = f64::from(u8::from(rng.chance(0.1)));
            let logistic = |x: f64| 1.0 / (1.0 + (-x).exp());
            let usual = -2.6 + 0.28 * orders - 0.006 * days + 0.4 * opens;
            // The offer moves people who hesitate: bargain hunters who read mail and have not ordered
            // lately. It does nothing for loyal customers and reminds unhappy ones to leave.
            let effect = 1.5 * discount * opens + 0.9 * f64::from(u8::from(days > 60.0)) * opens
                - 0.09 * orders
                - 1.8 * complained;
            let truth = [logistic(usual), logistic(usual + effect)];
            let offered = if random {
                rng.chance(0.5)
            } else {
                rng.chance(logistic(orders - 4.0))
            };
            Customer {
                bought: rng.chance(truth[usize::from(offered)]),
                features: vec![orders, days, opens, discount, years, complained],
                offered,
                truth,
            }
        })
        .collect()
}

/// Features on which the two groups differ more than chance allows: the test was not random.
pub fn unbalanced(customers: &[Customer]) -> Vec<(&'static str, f64)> {
    (0..FEATURES.len())
        .filter_map(|f| {
            let group = |offered: bool| -> Vec<f64> {
                customers
                    .iter()
                    .filter(|c| c.offered == offered)
                    .map(|c| c.features[f])
                    .collect()
            };
            let (a, b) = (group(true), group(false));
            let spread = ((std_dev(&a).powi(2) + std_dev(&b).powi(2)) / 2.0)
                .sqrt()
                .max(1e-9);
            let difference = (mean(&a) - mean(&b)) / spread;
            // More than a tenth of a standard deviation is the usual limit.
            (difference.abs() > 0.1).then_some((FEATURES[f], difference))
        })
        .collect()
}

/// Two models, one for customers who got the offer and one for those who did not.
pub struct Uplift {
    scaler: Scaler,
    with: LogReg,
    without: LogReg,
}

/// Every feature, its square and its product with every other one, so that an effect may depend on
/// two things together. Nothing here knows how the data was generated.
fn expand(features: &[f64]) -> Vec<f64> {
    let mut row = features.to_vec();
    for i in 0..features.len() {
        for j in i..features.len() {
            row.push(features[i] * features[j]);
        }
    }
    row
}

impl Uplift {
    pub fn fit(customers: &[Customer]) -> Result<Self, String> {
        let off = unbalanced(customers);
        if !off.is_empty() {
            let names: Vec<String> = off.iter().map(|(n, d)| format!("{n} ({d:+.2})")).collect();
            return Err(format!(
                "the customers with and without the offer were different people to begin with: {}. Without a random test nobody can say what the offer changed",
                names.join(", ")
            ));
        }
        let rows: Vec<Vec<f64>> = customers.iter().map(|c| expand(&c.features)).collect();
        let scaler = Scaler::fit(&rows);
        let model = |offered: bool| {
            let (x, y): (Vec<_>, Vec<_>) = customers
                .iter()
                .zip(&rows)
                .filter(|(c, _)| c.offered == offered)
                .map(|(c, r)| (scaler.apply(r), c.bought))
                .unzip();
            LogReg::fit(&x, &y, 300, 0.5, 1e-3)
        };
        let (with, without) = (model(true), model(false));
        Ok(Uplift {
            scaler,
            with,
            without,
        })
    }

    /// By how much the offer raises this customer's chance of buying.
    pub fn uplift(&self, features: &[f64]) -> f64 {
        let row = self.scaler.apply(&expand(features));
        self.with.probability(&row) - self.without.probability(&row)
    }

    pub fn buys_anyway(&self, features: &[f64]) -> f64 {
        self.without
            .probability(&self.scaler.apply(&expand(features)))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Money {
    /// Margin on an order at full price.
    pub margin: f64,
    /// What the offer costs when it is used.
    pub discount: f64,
    /// What a message costs.
    pub message: f64,
}

/// Expected extra profit from sending the offer to this customer.
pub fn worth(m: &Money, without: f64, with: f64) -> f64 {
    with * (m.margin - m.discount) - without * m.margin - m.message
}

/// Real extra orders and extra profit of a mailing, using the generated truth.
pub fn result<'a>(sent: impl Iterator<Item = &'a Customer>, m: &Money) -> (usize, f64, f64) {
    sent.fold((0, 0.0, 0.0), |(n, orders, profit), c| {
        (
            n + 1,
            orders + c.truth[1] - c.truth[0],
            profit + worth(m, c.truth[0], c.truth[1]),
        )
    })
}

/// The effect of the offer measured in the test itself, with its p-value.
pub fn average_effect(customers: &[Customer]) -> (f64, f64) {
    let rate = |offered: bool| {
        let bought: Vec<f64> = customers
            .iter()
            .filter(|c| c.offered == offered)
            .map(|c| f64::from(u8::from(c.bought)))
            .collect();
        (mean(&bought), bought.len() as f64)
    };
    let ((a, n), (b, m)) = (rate(true), rate(false));
    let error = (a * (1.0 - a) / n + b * (1.0 - b) / m).sqrt();
    (a - b, two_sided_p((a - b) / error))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONEY: Money = Money {
        margin: 30.0,
        discount: 8.0,
        message: 0.1,
    };

    #[test]
    fn a_campaign_that_was_not_random_is_refused() {
        let mut rng = Rng::new(1);
        let error = Uplift::fit(&campaign(5000, false, &mut rng)).err().unwrap();
        assert!(error.contains("orders last year"), "{error}");
        assert!(unbalanced(&campaign(20_000, true, &mut rng)).is_empty());
    }

    #[test]
    fn ranks_by_the_difference_and_not_by_loyalty() {
        let mut rng = Rng::new(2);
        let model = Uplift::fit(&campaign(20_000, true, &mut rng)).unwrap();
        // orders, days, opens, discount, years, complained
        let loyal = [12.0, 10.0, 0.5, 0.0, 6.0, 0.0];
        let hesitant = [1.0, 150.0, 0.9, 1.0, 2.0, 0.0];
        let unhappy = [1.0, 150.0, 0.9, 1.0, 2.0, 1.0];
        assert!(model.buys_anyway(&loyal) > model.buys_anyway(&hesitant));
        assert!(model.uplift(&hesitant) > model.uplift(&loyal) + 0.1);
        assert!(model.uplift(&unhappy) < model.uplift(&hesitant));
    }

    #[test]
    fn earns_more_than_mailing_everyone_or_the_likeliest_buyers() {
        let mut rng = Rng::new(3);
        let model = Uplift::fit(&campaign(20_000, true, &mut rng)).unwrap();
        let next = campaign(10_000, true, &mut rng);
        let ours = result(
            next.iter().filter(|c| {
                let without = model.buys_anyway(&c.features);
                worth(&MONEY, without, without + model.uplift(&c.features)) > 0.0
            }),
            &MONEY,
        );
        let mut likely: Vec<&Customer> = next.iter().collect();
        likely.sort_by(|a, b| {
            model
                .buys_anyway(&b.features)
                .total_cmp(&model.buys_anyway(&a.features))
        });
        let likeliest = result(likely.into_iter().take(ours.0), &MONEY);
        let everyone = result(next.iter(), &MONEY);
        assert!(ours.2 > 0.0 && ours.2 > everyone.2 && ours.2 > likeliest.2);
    }
}
