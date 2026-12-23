//! Regular customers who have gone quiet, judged against their own rhythm.
//!
//! "No order in 90 days" is wrong for most customers: a café that orders coffee weekly is lost long
//! before 90 days, a family that buys a fridge every few years is not lost at all. Here each customer's
//! gaps between orders give their usual rhythm; the chance of a silence this long, if they were still
//! buying as usual, says how worried to be. Customers are ranked by yearly spend at risk.

use czai::date::Date;
use czai::ml::Rng;
use czai::stats::{mean, median};

#[derive(Clone, Debug)]
pub struct Customer {
    pub id: String,
    pub orders: Vec<(Date, f64)>,
    /// Known only for generated data: did they stop buying before `today`?
    pub churned: bool,
    /// Known only for generated data: how many days ago they stopped.
    pub stopped_days_ago: Option<i64>,
}

pub fn today() -> Date {
    Date::new(2026, 12, 24).expect("date")
}

/// Regular buyers with their own rhythm (every 5 to 60 days); about a quarter stop at some point.
pub fn generate(n: usize, seed: u64) -> Vec<Customer> {
    let mut rng = Rng::new(seed);
    let start = Date::new(2025, 1, 1).expect("date");
    let horizon = start.until(today());
    (0..n)
        .map(|i| {
            let rhythm = rng.range(5, 61) as f64;
            let basket = rng.normal(800.0, 300.0).max(100.0) * 1000.0;
            let stops_at = if rng.chance(0.25) {
                Some(rng.range(120, horizon))
            } else {
                None
            };
            let mut day = rng.range(0, rhythm as i64 + 1) as f64;
            let mut orders = Vec::new();
            while (day as i64) < horizon {
                if stops_at.is_some_and(|s| day as i64 >= s) {
                    break;
                }
                orders.push((
                    start.add_days(day as i64),
                    (basket * rng.normal(1.0, 0.15)).max(50_000.0).round(),
                ));
                // Gaps vary around the rhythm (gamma-like: sum of two exponentials).
                let gap = rhythm * 0.5 * (-(rng.f64().max(1e-9)).ln() - (rng.f64().max(1e-9)).ln());
                day += gap.max(1.0);
            }
            // A customer who "stopped" in the last few weeks is not yet distinguishable from a slow one,
            // but still counts as churned: that is the hard part.
            Customer {
                id: format!("KH-{:05}", 40_000 + i),
                churned: stops_at.is_some(),
                stopped_days_ago: stops_at.map(|s| horizon - s),
                orders,
            }
        })
        .filter(|c| c.orders.len() >= 3)
        .collect()
}

#[derive(Debug, Clone)]
pub struct Quiet {
    pub id: String,
    pub usual_gap: f64,
    pub days_silent: i64,
    /// Chance of a silence at least this long if the customer still bought as usual.
    pub chance_if_active: f64,
    /// Expected yearly spend if they come back, in đồng.
    pub yearly_value: f64,
}

/// Rhythm and silence for one customer with at least three orders.
pub fn assess(c: &Customer, today: Date) -> Option<Quiet> {
    if c.orders.len() < 3 {
        return None;
    }
    let gaps: Vec<f64> = c
        .orders
        .windows(2)
        .map(|w| w[0].0.until(w[1].0) as f64)
        .collect();
    let usual = median(&gaps).max(1.0);
    let avg_gap = mean(&gaps).max(1.0);
    let silent = c.orders.last()?.0.until(today);
    // Gaps follow roughly a gamma distribution with shape 2 around the mean gap: the chance of a gap
    // longer than t is (1 + 2t/m)·e^(−2t/m).
    let x = 2.0 * silent as f64 / avg_gap;
    let chance = (1.0 + x) * (-x).exp();
    let basket = mean(&c.orders.iter().map(|o| o.1).collect::<Vec<_>>());
    Some(Quiet {
        id: c.id.clone(),
        usual_gap: usual,
        days_silent: silent,
        chance_if_active: chance,
        yearly_value: 365.0 / avg_gap * basket,
    })
}

/// Below this chance a silence is treated as "gone quiet".
pub const WORRY: f64 = 0.02;

/// Silent longer than this, a customer is long gone: win-back offers work best before.
pub const RECENT: i64 = 120;

/// Customers who went quiet recently (silent at most [`RECENT`] days), highest yearly value first:
/// the list to call this week.
pub fn gone_quiet(customers: &[Customer], today: Date) -> Vec<Quiet> {
    let mut out: Vec<Quiet> = customers
        .iter()
        .filter_map(|c| assess(c, today))
        .filter(|q| q.chance_if_active < WORRY && q.days_silent <= RECENT)
        .collect();
    out.sort_by(|a, b| b.yearly_value.total_cmp(&a.yearly_value));
    out
}

/// Share of customers who stopped `from..=to` days ago, and usually bought at most every `max_gap`
/// days, that a rule flags: how early it notices.
pub fn early(
    customers: &[Customer],
    from: i64,
    to: i64,
    max_gap: f64,
    flagged: impl Fn(&Customer) -> bool,
) -> (f64, usize) {
    let group: Vec<&Customer> = customers
        .iter()
        .filter(|c| c.stopped_days_ago.is_some_and(|d| (from..=to).contains(&d)))
        .filter(|c| assess(c, today()).is_some_and(|q| q.usual_gap <= max_gap))
        .collect();
    let caught = group.iter().filter(|c| flagged(c)).count();
    (caught as f64 / group.len().max(1) as f64, group.len())
}

/// Share of still-active customers who usually buy every `min_gap` days or less often that a rule
/// flags anyway: false alarms on slow buyers.
pub fn false_alarms(
    customers: &[Customer],
    min_gap: f64,
    flagged: impl Fn(&Customer) -> bool,
) -> (f64, usize) {
    let group: Vec<&Customer> = customers
        .iter()
        .filter(|c| !c.churned)
        .filter(|c| assess(c, today()).is_some_and(|q| q.usual_gap >= min_gap))
        .collect();
    let flagged_n = group.iter().filter(|c| flagged(c)).count();
    (flagged_n as f64 / group.len().max(1) as f64, group.len())
}

/// (precision, recall) of a flagging rule against who really stopped.
pub fn score(customers: &[Customer], flagged: impl Fn(&Customer) -> bool) -> (f64, f64, usize) {
    let flags: Vec<bool> = customers.iter().map(&flagged).collect();
    let n = flags.iter().filter(|f| **f).count();
    let right = customers
        .iter()
        .zip(&flags)
        .filter(|(c, f)| **f && c.churned)
        .count();
    let churned = customers.iter().filter(|c| c.churned).count();
    (
        right as f64 / n.max(1) as f64,
        right as f64 / churned.max(1) as f64,
        n,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn customer(gaps: &[i64], silent: i64) -> Customer {
        let mut d = today().add_days(-silent - gaps.iter().sum::<i64>());
        let mut orders = vec![(d, 500_000.0)];
        for g in gaps {
            d = d.add_days(*g);
            orders.push((d, 500_000.0));
        }
        Customer {
            id: "KH-1".into(),
            orders,
            churned: false,
            stopped_days_ago: None,
        }
    }

    #[test]
    fn the_same_silence_means_different_things_for_different_rhythms() {
        let weekly = assess(&customer(&[7, 6, 8, 7, 7], 40), today()).unwrap();
        let bimonthly = assess(&customer(&[60, 55, 65, 58], 40), today()).unwrap();
        assert!(
            weekly.chance_if_active < WORRY,
            "{}",
            weekly.chance_if_active
        );
        assert!(
            bimonthly.chance_if_active > 0.3,
            "{}",
            bimonthly.chance_if_active
        );
    }

    #[test]
    fn yearly_value_follows_rhythm_and_basket() {
        let q = assess(&customer(&[10, 10, 10], 5), today()).unwrap();
        assert!((q.yearly_value - 36.5 * 500_000.0).abs() < 1.0);
    }

    #[test]
    fn rhythm_notices_frequent_buyers_early_and_spares_slow_ones() {
        let customers = generate(4000, 1);
        let t = today();
        let rhythm = |c: &Customer| assess(c, t).is_some_and(|q| q.chance_if_active < WORRY);
        let days90 = |c: &Customer| c.orders.last().is_some_and(|o| o.0.until(t) > 90);
        let days60 = |c: &Customer| c.orders.last().is_some_and(|o| o.0.until(t) > 60);
        let (precision, _, _) = score(&customers, rhythm);
        assert!(precision > 0.85, "precision {precision}");
        let (r, n) = early(&customers, 15, 60, 15.0, rhythm);
        let (r90, _) = early(&customers, 15, 60, 15.0, days90);
        assert!(
            n > 10 && r > r90 + 0.3,
            "frequent buyers who stopped 15-60 days ago: rhythm {r}, 90-day rule {r90} (n={n})"
        );
        let (fa, m) = false_alarms(&customers, 40.0, rhythm);
        let (fa60, _) = false_alarms(&customers, 40.0, days60);
        assert!(
            m > 50 && fa < fa60,
            "slow active buyers flagged: rhythm {fa}, 60-day rule {fa60}"
        );
    }
}
