//! Reads an A/B test the way a careful statistician would: is the split sound, has it run whole
//! weeks, is the difference real, and may we stop now?
//!
//! Looking every day and stopping at the first "significant" result finds winners that do not exist.
//! This reader uses a sequential test (a mixture sequential probability ratio test), whose error rate
//! holds no matter how often somebody looks.

use czai::ml::Rng;
use czai::stats::{chi_squared_p, normal_cdf, normal_quantile, two_sided_p};

/// Visitors and buyers of both variants on one day.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Day {
    pub visitors: [u64; 2],
    pub buyers: [u64; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// Share of visitors sent to variant B.
    pub share_b: f64,
    /// Accepted chance of calling a winner when there is no difference.
    pub alpha: f64,
    /// The smallest relative change worth acting on, 0.05 for 5%.
    pub worthwhile: f64,
}

impl Default for Plan {
    fn default() -> Self {
        Plan {
            share_b: 0.5,
            alpha: 0.05,
            worthwhile: 0.05,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    /// The visitors were not split as planned: no result can be trusted.
    Broken(String),
    KeepRunning(String),
    UseB,
    KeepA,
    /// Long enough to have seen a worthwhile change, and none is there.
    NoDifference,
}

#[derive(Clone, Debug)]
pub struct Reading {
    pub verdict: Verdict,
    pub rate: [f64; 2],
    /// Relative change of B against A, with an interval that holds at every look.
    pub lift: f64,
    pub interval: (f64, f64),
    /// The p-value that is safe to check daily.
    pub p_always_valid: f64,
    /// The p-value of an ordinary test, only right when looked at once.
    pub p_once: f64,
}

fn totals(days: &[Day]) -> Day {
    days.iter().fold(Day::default(), |mut t, d| {
        for v in 0..2 {
            t.visitors[v] += d.visitors[v];
            t.buyers[v] += d.buyers[v];
        }
        t
    })
}

/// The chance of a split this uneven if visitors were divided as planned.
pub fn split_p(days: &[Day], share_b: f64) -> f64 {
    let t = totals(days);
    let n = (t.visitors[0] + t.visitors[1]) as f64;
    let expected = [n * (1.0 - share_b), n * share_b];
    let chi: f64 = (0..2)
        .map(|v| (t.visitors[v] as f64 - expected[v]).powi(2) / expected[v].max(1e-9))
        .sum();
    chi_squared_p(chi, 1)
}

/// Visitors needed per variant to notice a relative change with 80% power.
pub fn visitors_needed(rate: f64, relative: f64, alpha: f64) -> u64 {
    let other = rate * (1.0 + relative);
    let z = normal_quantile(1.0 - alpha / 2.0) + normal_quantile(0.8);
    let variance = rate * (1.0 - rate) + other * (1.0 - other);
    (z * z * variance / (rate - other).powi(2)).ceil() as u64
}

pub fn read(days: &[Day], plan: &Plan) -> Reading {
    let t = totals(days);
    let n = t.visitors.map(|n| n.max(1) as f64);
    let rate = [t.buyers[0] as f64 / n[0], t.buyers[1] as f64 / n[1]];
    let difference = rate[1] - rate[0];
    let pooled = (t.buyers[0] + t.buyers[1]) as f64 / (n[0] + n[1]);
    let spread = pooled * (1.0 - pooled);
    // Variance of the difference in rates.
    let v = (spread * (1.0 / n[0] + 1.0 / n[1])).max(1e-12);
    let p_once = two_sided_p(difference / v.sqrt());
    // Mixture over effects around the smallest worthwhile one.
    let tau = (rate[0].max(1e-6) * plan.worthwhile * 2.0).powi(2);
    let ratio = (v / (v + tau)).sqrt() * (difference.powi(2) * tau / (2.0 * v * (v + tau))).exp();
    let radius =
        (2.0 * v * (v + tau) / tau * ((1.0 / plan.alpha).ln() + 0.5 * ((v + tau) / v).ln())).sqrt();
    let relative = |d: f64| if rate[0] > 0.0 { d / rate[0] } else { 0.0 };
    let mut reading = Reading {
        verdict: Verdict::NoDifference,
        rate,
        lift: relative(difference),
        interval: (relative(difference - radius), relative(difference + radius)),
        p_always_valid: (1.0 / ratio).min(1.0),
        p_once,
    };
    reading.verdict = verdict(days, plan, &t, &reading);
    reading
}

fn verdict(days: &[Day], plan: &Plan, t: &Day, r: &Reading) -> Verdict {
    let split = split_p(days, plan.share_b);
    if split < 0.001 {
        let got = 100.0 * t.visitors[1] as f64 / (t.visitors[0] + t.visitors[1]).max(1) as f64;
        return Verdict::Broken(format!(
            "B got {got:.1}% of the visitors instead of {:.0}%; that happens by chance less than once in {:.0} tests. Look for redirects, bots or lost tracking before reading any result",
            plan.share_b * 100.0,
            (1.0 / split.max(1e-12)).min(1e9)
        ));
    }
    if days.len() < 7 || !days.len().is_multiple_of(7) {
        let more = 7 - days.len() % 7;
        return Verdict::KeepRunning(format!(
            "{more} more day{} to have whole weeks: weekend visitors buy differently",
            if more == 1 { "" } else { "s" }
        ));
    }
    if r.p_always_valid < plan.alpha {
        return if r.lift > 0.0 {
            Verdict::UseB
        } else {
            Verdict::KeepA
        };
    }
    let needed = visitors_needed(r.rate[0].max(1e-4), plan.worthwhile, plan.alpha);
    let have = t.visitors[0].min(t.visitors[1]);
    if have < needed {
        let per_day = have as f64 / days.len() as f64;
        let more = ((needed - have) as f64 / per_day.max(1.0) / 7.0).ceil() * 7.0;
        return Verdict::KeepRunning(format!(
            "about {more:.0} more days to be able to see a change of {:.0}%",
            plan.worthwhile * 100.0
        ));
    }
    Verdict::NoDifference
}

/// The common habit: look every day and stop at the first p < 0.05.
pub fn peeking(days: &[Day]) -> Option<usize> {
    (1..=days.len()).find(|d| {
        let r = read(&days[..*d], &Plan::default());
        r.p_once < 0.05
    })
}

/// The day this reader gives a final answer, and the answer.
pub fn first_answer(days: &[Day], plan: &Plan) -> Option<(usize, Verdict)> {
    (1..=days.len()).find_map(|d| match read(&days[..d], plan).verdict {
        Verdict::KeepRunning(_) => None,
        v => Some((d, v)),
    })
}

/// How a test is simulated.
#[derive(Clone, Copy, Debug)]
pub struct World {
    pub visitors_per_day: f64,
    pub rate: f64,
    /// True relative change of B.
    pub lift: f64,
    pub share_b: f64,
    /// Share of B's visitors whose visit is not recorded: a common fault.
    pub lost_b: f64,
}

/// A binomial draw; the normal approximation is close enough for the sizes used here.
fn binomial(n: f64, p: f64, rng: &mut Rng) -> u64 {
    if n < 200.0 {
        return (0..n as u64).filter(|_| rng.chance(p)).count() as u64;
    }
    rng.normal(n * p, (n * p * (1.0 - p)).sqrt())
        .round()
        .clamp(0.0, n) as u64
}

pub fn simulate(w: &World, days: usize, rng: &mut Rng) -> Vec<Day> {
    (0..days)
        .map(|d| {
            let weekend = d % 7 >= 5;
            let n = w.visitors_per_day
                * if weekend { 0.7 } else { 1.0 }
                * rng.normal(1.0, 0.05).max(0.5);
            let rate = w.rate * if weekend { 1.2 } else { 1.0 };
            let b = binomial(n.round(), w.share_b, rng);
            let a = n.round() as u64 - b;
            let b = binomial(b as f64, 1.0 - w.lost_b, rng);
            Day {
                visitors: [a, b],
                buyers: [
                    binomial(a as f64, rate, rng),
                    binomial(b as f64, rate * (1.0 + w.lift), rng),
                ],
            }
        })
        .collect()
}

/// The chance that B is better, for people who ask; not used for the verdict.
pub fn chance_b_is_better(r: &Reading, days: &[Day]) -> f64 {
    let t = totals(days);
    let v: f64 = (0..2)
        .map(|i| r.rate[i] * (1.0 - r.rate[i]) / t.visitors[i].max(1) as f64)
        .sum();
    normal_cdf((r.rate[1] - r.rate[0]) / v.max(1e-12).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(lift: f64) -> World {
        World {
            visitors_per_day: 4000.0,
            rate: 0.05,
            lift,
            share_b: 0.5,
            lost_b: 0.0,
        }
    }

    #[test]
    fn an_uneven_split_stops_the_reading() {
        let days = vec![
            Day {
                visitors: [5000, 4600],
                buyers: [250, 300]
            };
            14
        ];
        assert!(matches!(
            read(&days, &Plan::default()).verdict,
            Verdict::Broken(_)
        ));
        // The same numbers are fine when the split was planned that way.
        let plan = Plan {
            share_b: 4600.0 / 9600.0,
            ..Plan::default()
        };
        assert_eq!(read(&days, &plan).verdict, Verdict::UseB);
    }

    #[test]
    fn whole_weeks_only() {
        let days = vec![
            Day {
                visitors: [5000, 5000],
                buyers: [250, 400]
            };
            9
        ];
        match read(&days, &Plan::default()).verdict {
            Verdict::KeepRunning(why) => assert!(why.starts_with("5 more days"), "{why}"),
            v => panic!("{v:?}"),
        }
    }

    #[test]
    fn looking_every_day_stays_within_the_error_rate() {
        let mut rng = Rng::new(8);
        let tests = 400;
        let (mut wrong, mut peeked) = (0, 0);
        for _ in 0..tests {
            let days = simulate(&world(0.0), 42, &mut rng);
            peeked += usize::from(peeking(&days).is_some());
            wrong += usize::from(matches!(
                first_answer(&days, &Plan::default()),
                Some((_, Verdict::UseB | Verdict::KeepA))
            ));
        }
        assert!(wrong * 100 <= tests * 5, "{wrong} of {tests}");
        assert!(
            peeked * 100 >= tests * 20,
            "peeking finds false winners: {peeked}"
        );
    }

    #[test]
    fn a_real_change_is_found_and_empty_data_is_harmless() {
        let mut rng = Rng::new(2);
        let days = simulate(&world(0.2), 42, &mut rng);
        assert!(matches!(
            first_answer(&days, &Plan::default()),
            Some((_, Verdict::UseB))
        ));
        assert!(matches!(
            read(&[], &Plan::default()).verdict,
            Verdict::KeepRunning(_)
        ));
        // The textbook example: 5% against 6%, 80% power.
        assert!((8_000..8_400).contains(&visitors_needed(0.05, 0.2, 0.05)));
    }
}
