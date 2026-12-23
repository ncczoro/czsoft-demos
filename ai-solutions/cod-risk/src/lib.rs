//! Cash-on-delivery orders scored for refusal risk, and a deposit asked only where it pays.
//!
//! A refused COD parcel costs the shop shipping both ways and handling. Asking every customer for a
//! deposit loses honest customers who will not pay first. A logistic regression estimates each
//! order's refusal chance from signals a shop already has, and the decision compares the expected
//! profit of shipping COD with that of asking for a deposit.

use czai::ml::{LogReg, Rng, Scaler};

#[derive(Clone, Debug)]
pub struct Order {
    pub past_orders: u32,
    pub past_refusals: u32,
    pub value: i64,
    pub remote: bool,
    pub night: bool,
    pub phone_ok: bool,
    pub address_detail: bool,
    pub from_chat: bool,
    /// Share of the list price taken off.
    pub discount: f64,
}

pub const SIGNALS: [&str; 11] = [
    "new customer",
    "few past orders",
    "refused before",
    "share of past orders refused",
    "order value (log)",
    "remote province",
    "ordered 0:00–5:00",
    "phone number not valid",
    "no house number or street",
    "ordered by chat",
    "discount share",
];

pub fn features(o: &Order) -> Vec<f64> {
    let b = |x: bool| f64::from(u8::from(x));
    vec![
        b(o.past_orders == 0),
        (1.0 + o.past_orders as f64).ln(),
        b(o.past_refusals > 0),
        o.past_refusals as f64 / o.past_orders.max(1) as f64,
        (o.value as f64 / 100_000.0).ln(),
        b(o.remote),
        b(o.night),
        b(!o.phone_ok),
        b(!o.address_detail),
        b(o.from_chat),
        o.discount,
    ]
}

/// The rule that generates refusals in the sample data; the model never sees it.
pub fn hidden_refusal_chance(o: &Order) -> f64 {
    let f = features(o);
    let logit = -4.0 + 1.0 * f[0] - 0.3 * f[1]
        + 0.8 * f[2]
        + 2.2 * f[3]
        + 0.3 * f[4]
        + 0.5 * f[5]
        + 0.7 * f[6]
        + 1.5 * f[7]
        + 0.9 * f[8]
        + 0.4 * f[9]
        + 1.2 * f[10];
    1.0 / (1.0 + (-logit).exp())
}

/// `n` orders with values from 90,000 đ up to `max_value`.
pub fn generate(n: usize, max_value: i64, seed: u64) -> Vec<(Order, bool)> {
    let mut rng = Rng::new(seed);
    (0..n)
        .map(|_| {
            let past_orders = if rng.chance(0.45) {
                0
            } else {
                rng.range(1, 25) as u32
            };
            let past_refusals = (0..past_orders).filter(|_| rng.chance(0.08)).count() as u32;
            let o = Order {
                past_orders,
                past_refusals,
                value: 1_000 * rng.range(90, max_value / 1_000),
                remote: rng.chance(0.3),
                night: rng.chance(0.08),
                phone_ok: !rng.chance(0.04),
                address_detail: !rng.chance(0.12),
                from_chat: rng.chance(0.5),
                discount: if rng.chance(0.3) {
                    rng.f64() * 0.5
                } else {
                    0.0
                },
            };
            let refused = rng.chance(hidden_refusal_chance(&o));
            (o, refused)
        })
        .collect()
}

/// Money in đồng per order.
pub struct Costs {
    /// Shipping out and back, plus handling, when a parcel is refused.
    pub refusal: f64,
    /// Margin as a share of the order value.
    pub margin: f64,
    /// Honest customers who walk away when asked for a deposit.
    pub honest_walk_away: f64,
    /// Customers who would refuse and pay a deposit anyway (then keep the parcel).
    pub refuser_pays: f64,
}

pub const COSTS: Costs = Costs {
    refusal: 70_000.0,
    margin: 0.25,
    honest_walk_away: 0.25,
    refuser_pays: 0.15,
};

impl Costs {
    /// Expected profit of shipping COD and of asking for a deposit, for a refusal chance `p`.
    pub fn expected(&self, o: &Order, p: f64) -> (f64, f64) {
        let margin = self.margin * o.value as f64;
        let cod = (1.0 - p) * margin - p * self.refusal;
        let deposit =
            (1.0 - p) * (1.0 - self.honest_walk_away) * margin + p * self.refuser_pays * margin;
        (cod, deposit)
    }

    /// What actually happens to an order under a decision, given whether the customer would refuse.
    pub fn outcome(&self, o: &Order, deposit: bool, refuses: bool) -> f64 {
        let margin = self.margin * o.value as f64;
        match (deposit, refuses) {
            (false, false) => margin,
            (false, true) => -self.refusal,
            (true, false) => (1.0 - self.honest_walk_away) * margin,
            (true, true) => self.refuser_pays * margin,
        }
    }
}

pub struct Model {
    scaler: Scaler,
    reg: LogReg,
}

impl Model {
    pub fn fit(orders: &[(Order, bool)]) -> Self {
        let rows: Vec<Vec<f64>> = orders.iter().map(|(o, _)| features(o)).collect();
        let scaler = Scaler::fit(&rows);
        let scaled: Vec<Vec<f64>> = rows.iter().map(|r| scaler.apply(r)).collect();
        let labels: Vec<bool> = orders.iter().map(|(_, r)| *r).collect();
        Model {
            reg: LogReg::fit(&scaled, &labels, 300, 0.1, 1e-4),
            scaler,
        }
    }

    pub fn chance(&self, o: &Order) -> f64 {
        self.reg.probability(&self.scaler.apply(&features(o)))
    }

    /// The three signals that raise this order's risk most, for the person who decides.
    pub fn reasons(&self, o: &Order) -> Vec<&'static str> {
        let c = self.reg.contributions(&self.scaler.apply(&features(o)));
        let mut idx: Vec<usize> = (0..c.len()).filter(|&i| c[i] > 0.15).collect();
        // "Few past orders" says nothing more than "new customer".
        if idx.contains(&0) {
            idx.retain(|&i| i != 1);
        }
        idx.sort_by(|a, b| c[*b].total_cmp(&c[*a]));
        idx.into_iter().take(3).map(|i| SIGNALS[i]).collect()
    }

    pub fn ask_deposit(&self, o: &Order) -> bool {
        let (cod, deposit) = COSTS.expected(o, self.chance(o));
        deposit > cod
    }
}

/// Profit of a policy over orders, with counts of refused parcels shipped and honest customers asked.
pub fn evaluate(orders: &[(Order, bool)], ask: impl Fn(&Order) -> bool) -> (f64, usize, usize) {
    let (mut profit, mut refused_shipped, mut honest_asked) = (0.0, 0, 0);
    for (o, refuses) in orders {
        let deposit = ask(o);
        profit += COSTS.outcome(o, deposit, *refuses);
        refused_shipped += usize::from(!deposit && *refuses);
        honest_asked += usize::from(deposit && !*refuses);
    }
    (profit, refused_shipped, honest_asked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposit_pays_only_when_the_risk_is_high() {
        let o = Order {
            past_orders: 3,
            past_refusals: 0,
            value: 300_000,
            remote: false,
            night: false,
            phone_ok: true,
            address_detail: true,
            from_chat: false,
            discount: 0.0,
        };
        let (cod, deposit) = COSTS.expected(&o, 0.05);
        assert!(cod > deposit);
        let (cod, deposit) = COSTS.expected(&o, 0.6);
        assert!(deposit > cod);
    }

    #[test]
    fn model_policy_beats_shipping_everything_and_asking_every_new_customer() {
        let data = generate(20_000, 400_000, 5);
        let (train, test) = data.split_at(14_000);
        let model = Model::fit(train);
        let (all_cod, ..) = evaluate(test, |_| false);
        let (new_only, ..) = evaluate(test, |o| o.past_orders == 0);
        let (scored, ..) = evaluate(test, |o| model.ask_deposit(o));
        assert!(
            scored > all_cod && scored > new_only,
            "{scored} vs {all_cod} and {new_only}"
        );
        let scores: Vec<f64> = test.iter().map(|(o, _)| model.chance(o)).collect();
        let labels: Vec<bool> = test.iter().map(|(_, r)| *r).collect();
        let hidden: Vec<f64> = test.iter().map(|(o, _)| hidden_refusal_chance(o)).collect();
        let ceiling = czai::ml::auc(&hidden, &labels);
        assert!(czai::ml::auc(&scores, &labels) > ceiling - 0.02);
    }
}
