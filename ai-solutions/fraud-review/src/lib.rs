//! Puts the card payments most likely to be fraud in front of a reviewer, with the reasons.
//!
//! A bank can look at a hundred cards a day, not at ten thousand payments. What matters is how many
//! of those hundred were really misused. The model is a logistic regression over features that
//! describe habits: what this customer usually spends, and what happened lately at this terminal.
//!
//! The payments come from the simulator described in the open handbook "Reproducible machine learning
//! for credit card fraud detection" (Le Borgne et al.), so the result can be compared with the
//! figures published there.

use czai::ml::{LogReg, Rng, Scaler};
use std::collections::BTreeSet;

pub const CUSTOMERS: usize = 5000;
pub const TERMINALS: usize = 10_000;
pub const DAYS: usize = 140;
/// First day of the training week in the handbook, 25 July counted from 1 April.
pub const TRAIN: usize = 115;
/// Fraud becomes known this many days after the payment.
pub const DELAY: usize = 7;

#[derive(Clone, Copy, Debug)]
pub struct Payment {
    pub customer: usize,
    pub terminal: usize,
    pub amount: f64,
    /// Days since the start, with the time of day as a fraction.
    pub time: f64,
    pub fraud: bool,
}

impl Payment {
    pub fn day(&self) -> usize {
        self.time as usize
    }
}

fn poisson(mean: f64, rng: &mut Rng) -> usize {
    let (limit, mut k, mut p) = ((-mean).exp(), 0, rng.f64());
    while p > limit {
        k += 1;
        p *= rng.f64();
    }
    k
}

/// The handbook's simulator: customers pay at terminals within reach; three kinds of fraud.
pub fn simulate(seed: u64) -> Vec<Payment> {
    let mut rng = Rng::new(seed);
    let place = |rng: &mut Rng| (rng.f64() * 100.0, rng.f64() * 100.0);
    let terminals: Vec<(f64, f64)> = (0..TERMINALS).map(|_| place(&mut rng)).collect();
    let mut all = Vec::new();
    for customer in 0..CUSTOMERS {
        let (x, y) = place(&mut rng);
        let mean = 5.0 + 95.0 * rng.f64();
        let per_day = 4.0 * rng.f64();
        let near: Vec<usize> = (0..TERMINALS)
            .filter(|t| (terminals[*t].0 - x).powi(2) + (terminals[*t].1 - y).powi(2) < 25.0)
            .collect();
        if near.is_empty() {
            continue;
        }
        for day in 0..DAYS {
            for _ in 0..poisson(per_day, &mut rng) {
                let second = rng.normal(43_200.0, 20_000.0);
                if second <= 0.0 || second >= 86_400.0 {
                    continue;
                }
                let mut amount = rng.normal(mean, mean / 2.0);
                if amount < 0.0 {
                    amount = rng.f64() * 2.0 * mean;
                }
                let terminal = *rng.pick(&near);
                all.push(Payment {
                    customer,
                    terminal,
                    amount,
                    time: day as f64 + second / 86_400.0,
                    fraud: false,
                });
            }
        }
    }
    all.sort_by(|a, b| a.time.total_cmp(&b.time));
    // 1: unusually large. 2: two terminals a day are tampered with for four weeks. 3: three cards a
    // day are stolen; for two weeks a third of their payments are five times as large.
    for p in &mut all {
        p.fraud = p.amount > 220.0;
    }
    let (by_customer, by_terminal) = (
        group(&all, CUSTOMERS, |p| p.customer),
        group(&all, TERMINALS, |p| p.terminal),
    );
    let within = |list: &[usize], all: &[Payment], day: usize, length: usize| -> Vec<usize> {
        list.iter()
            .copied()
            .filter(|i| (day..day + length).contains(&all[*i].day()))
            .collect()
    };
    for day in 0..DAYS {
        for _ in 0..2 {
            for i in within(
                &by_terminal[rng.range(0, TERMINALS as i64) as usize],
                &all,
                day,
                28,
            ) {
                all[i].fraud = true;
            }
        }
    }
    for day in 0..DAYS {
        for _ in 0..3 {
            let mut list = within(
                &by_customer[rng.range(0, CUSTOMERS as i64) as usize],
                &all,
                day,
                14,
            );
            rng.shuffle(&mut list);
            for i in list.iter().take(list.len() / 3) {
                all[*i].amount *= 5.0;
                all[*i].fraud = true;
            }
        }
    }
    all
}

/// Positions of each customer's or terminal's payments, in order of time.
fn group(all: &[Payment], n: usize, key: impl Fn(&Payment) -> usize) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); n];
    for (i, p) in all.iter().enumerate() {
        out[key(p)].push(i);
    }
    out
}

/// Which description of a payment the model gets.
#[derive(Clone, Copy, PartialEq)]
pub enum View {
    /// The fifteen columns of the handbook.
    Handbook,
    /// The same, plus how this payment compares with the customer's habits.
    Habits,
}

pub const NAMES: [&str; 20] = [
    "large sum",
    "weekend",
    "night",
    "payments today",
    "payments this week",
    "payments this month",
    "average today",
    "average this week",
    "average this month",
    "terminal busy (day)",
    "terminal busy (week)",
    "terminal busy (month)",
    "fraud at this terminal the day before last week",
    "fraud at this terminal in an earlier week",
    "fraud at this terminal in an earlier month",
    "far above this customer's usual sum",
    "another unusual sum in two weeks",
    "sum above what almost anyone pays",
    "terminal had fraud lately",
    "unusual sum at a terminal with fraud",
];

pub struct History {
    all: Vec<Payment>,
    by_customer: Vec<Vec<usize>>,
    by_terminal: Vec<Vec<usize>>,
}

impl History {
    pub fn new(all: Vec<Payment>) -> Self {
        let by_customer = group(&all, CUSTOMERS, |p| p.customer);
        let by_terminal = group(&all, TERMINALS, |p| p.terminal);
        Self {
            all,
            by_customer,
            by_terminal,
        }
    }

    pub fn payments(&self) -> &[Payment] {
        &self.all
    }

    pub fn of_day(&self, day: usize) -> std::ops::Range<usize> {
        self.all.partition_point(|p| p.day() < day)..self.all.partition_point(|p| p.day() <= day)
    }

    /// Payments of `list` in the `days` up to `end`, which counts itself.
    fn window(&self, list: &[usize], end: f64, days: f64) -> impl Iterator<Item = &Payment> {
        let from = list.partition_point(|i| self.all[*i].time <= end - days);
        let to = list.partition_point(|i| self.all[*i].time <= end);
        list[from..to].iter().map(|i| &self.all[*i])
    }

    /// Everything known about payment `i` at the moment it happened. Fraud counts only once it has
    /// been reported, a week later: using it earlier would be cheating.
    pub fn features(&self, i: usize, view: View) -> Vec<f64> {
        let p = &self.all[i];
        let (mine, theirs) = (&self.by_customer[p.customer], &self.by_terminal[p.terminal]);
        let mut out = vec![
            p.amount,
            f64::from(u8::from(matches!(p.day() % 7, 0 | 6))),
            f64::from(u8::from(p.time.fract() <= 0.25)),
        ];
        let spans = [1.0, 7.0, 30.0];
        let sums = spans.map(|d| {
            self.window(mine, p.time, d)
                .fold((0.0, 0.0), |(n, s), q| (n + 1.0, s + q.amount))
        });
        out.extend(sums.map(|(n, _)| n));
        out.extend(sums.map(|(n, s)| s / n));
        let seen = spans.map(|d| {
            self.window(theirs, p.time - DELAY as f64, d)
                .fold((0.0, 0.0), |(n, f), q| {
                    (n + 1.0, f + f64::from(u8::from(q.fraud)))
                })
        });
        out.extend(seen.map(|(n, _)| n));
        out.extend(seen.map(|(n, f)| if n > 0.0 { f / n } else { 0.0 }));
        if view == View::Handbook {
            return out;
        }
        // What this customer usually pays: the middle of the month before, which one theft cannot move.
        let mut usual: Vec<f64> = self.window(mine, p.time, 30.0).map(|q| q.amount).collect();
        usual.sort_by(f64::total_cmp);
        let middle = usual[usual.len() / 2].max(1.0);
        let times = |amount: f64| (amount / middle).max(1.0).ln();
        let odd = |q: &&Payment| q.amount > 3.0 * middle;
        let others = self.window(mine, p.time, 14.0).filter(odd).count() as f64
            - f64::from(u8::from(odd(&p)));
        let risk = seen[1].1 + seen[2].1;
        let terminal = f64::from(u8::from(risk > 0.0));
        out.extend([
            times(p.amount),
            others.min(5.0),
            f64::from(u8::from(p.amount > 200.0)),
            terminal,
            terminal * times(p.amount),
        ]);
        out
    }
}

pub struct Model {
    scaler: Scaler,
    fit: LogReg,
    view: View,
}

impl Model {
    /// Trains on the week that starts at `first`.
    pub fn train(h: &History, first: usize, view: View) -> Self {
        let days = first..first + 7;
        let rows: Vec<usize> = days.flat_map(|d| h.of_day(d)).collect();
        let x: Vec<Vec<f64>> = rows.iter().map(|i| h.features(*i, view)).collect();
        let labels: Vec<bool> = rows.iter().map(|i| h.all[*i].fraud).collect();
        let scaler = Scaler::fit(&x);
        let x: Vec<Vec<f64>> = x.iter().map(|r| scaler.apply(r)).collect();
        Self {
            fit: LogReg::fit(&x, &labels, 600, 3.0, 0.0),
            scaler,
            view,
        }
    }

    pub fn score(&self, h: &History, i: usize) -> f64 {
        self.fit
            .probability(&self.scaler.apply(&h.features(i, self.view)))
    }

    /// The features that raised this payment's score most.
    pub fn reasons(&self, h: &History, i: usize) -> Vec<&'static str> {
        let push = self
            .fit
            .contributions(&self.scaler.apply(&h.features(i, self.view)));
        let mut order: Vec<usize> = (0..push.len()).filter(|j| push[*j] > 0.5).collect();
        order.sort_by(|a, b| push[*b].total_cmp(&push[*a]));
        order.into_iter().take(3).map(|j| NAMES[j]).collect()
    }
}

/// A payment of the test week with the score a method gave it.
pub struct Scored {
    pub index: usize,
    pub score: f64,
}

/// The week after training and delay, day by day. Cards already known as stolen are left out, as in
/// the handbook: they are blocked.
pub fn test_week(h: &History, train: usize, score: impl Fn(usize) -> f64) -> Vec<Vec<Scored>> {
    let stolen_on = |day: usize| {
        h.of_day(day)
            .map(|i| h.all[i])
            .filter(|p| p.fraud)
            .map(|p| p.customer)
            .collect::<BTreeSet<_>>()
    };
    let mut known: BTreeSet<usize> = (train..train + 7).flat_map(stolen_on).collect();
    (0..7)
        .map(|d| {
            known.extend(stolen_on(train + 7 + d - 1));
            h.of_day(train + 7 + DELAY + d)
                .filter(|i| !known.contains(&h.all[*i].customer))
                .map(|index| Scored {
                    index,
                    score: score(index),
                })
                .collect()
        })
        .collect()
}

/// Of the `k` cards with the highest score each day, the share really misused that day. Cards found
/// are blocked and do not come up again.
pub fn card_precision(h: &History, week: &[Vec<Scored>], k: usize) -> (f64, usize, f64) {
    let mut blocked = BTreeSet::new();
    let (mut found, mut value) = (0, 0.0);
    for day in week {
        let mut cards: std::collections::BTreeMap<usize, (f64, f64)> =
            std::collections::BTreeMap::new();
        for s in day
            .iter()
            .filter(|s| !blocked.contains(&h.all[s.index].customer))
        {
            let p = &h.all[s.index];
            let card = cards.entry(p.customer).or_insert((0.0, 0.0));
            card.0 = card.0.max(s.score);
            card.1 += if p.fraud { p.amount } else { 0.0 };
        }
        let mut order: Vec<(usize, (f64, f64))> = cards.into_iter().collect();
        order.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
        for (card, (_, fraud)) in order.into_iter().take(k).filter(|(_, (_, f))| *f > 0.0) {
            found += 1;
            value += fraud;
            blocked.insert(card);
        }
    }
    (found as f64 / (k * week.len()) as f64, found, value)
}

/// Average precision: precision at every fraud found, going down the list.
pub fn average_precision(scores: &[f64], labels: &[bool]) -> f64 {
    let mut order: Vec<usize> = (0..scores.len()).collect();
    order.sort_by(|a, b| scores[*b].total_cmp(&scores[*a]));
    let (mut hits, mut sum) = (0.0, 0.0);
    for (rank, i) in order.iter().enumerate() {
        if labels[*i] {
            hits += 1.0;
            sum += hits / (rank + 1) as f64;
        }
    }
    sum / f64::max(hits, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn average_precision_by_hand() {
        assert_eq!(
            average_precision(&[0.9, 0.8, 0.7, 0.6], &[true, false, true, false]),
            f64::midpoint(1.0, 2.0 / 3.0)
        );
        assert_eq!(average_precision(&[0.1], &[false]), 0.0);
    }

    fn history() -> History {
        let p = |time: f64, amount: f64, fraud| Payment {
            customer: 1,
            terminal: 2,
            amount,
            time,
            fraud,
        };
        History::new(vec![
            p(1.5, 10.0, true),
            p(3.0, 20.0, false),
            p(8.4, 30.0, true),
            p(8.6, 200.0, false),
        ])
    }

    #[test]
    fn fraud_is_used_only_after_it_was_reported() {
        let h = history();
        // At 8.4 the fraud of day 1.5 is not a week old yet; at 8.6 it is.
        assert_eq!(h.features(2, View::Handbook)[13], 0.0);
        assert_eq!(h.features(3, View::Handbook)[13], 1.0);
        // The fraud of the same morning must not leak into the evening.
        assert_eq!(h.features(3, View::Handbook)[12], 1.0);
        assert_eq!(h.features(3, View::Handbook)[9], 1.0);
    }

    #[test]
    fn habits_come_from_the_customers_own_payments() {
        let h = history();
        let f = h.features(3, View::Habits);
        assert_eq!((f[3], f[4], f[5]), (2.0, 3.0, 4.0));
        assert_eq!(f[6], 115.0);
        assert!((f[15] - (200.0f64 / 30.0).ln()).abs() < 1e-9);
        assert_eq!(f.len(), NAMES.len());
    }

    #[test]
    fn a_blocked_card_is_not_counted_twice() {
        let h = history();
        let week = vec![
            vec![Scored {
                index: 0,
                score: 0.9,
            }],
            vec![Scored {
                index: 2,
                score: 0.9,
            }],
        ];
        let (precision, found, value) = card_precision(&h, &week, 1);
        assert_eq!((precision, found, value), (0.5, 1, 10.0));
    }
}
