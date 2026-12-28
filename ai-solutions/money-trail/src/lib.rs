//! Follows money through a network of accounts and brings suspicious patterns to an investigator.
//!
//! Three patterns that a single payment never shows: cash split into sums just under the reporting
//! limit, money that comes back to where it started, and accounts that only pass money on. Each finding
//! is a list of real transfers in order of time, not a score.

use czai::ml::Rng;
use std::collections::BTreeSet;

/// Account 0 is the cash desk: paying in cash is a transfer from it, taking cash out is one to it.
pub const CASH: usize = 0;
/// Cash above this sum must be reported, so people who hide stay below it. In euros.
pub const LIMIT: f64 = 10_000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transfer {
    pub from: usize,
    pub to: usize,
    pub amount: f64,
    /// Days since the start.
    pub day: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pattern {
    SplitCash,
    Circle,
    PassThrough,
}

impl Pattern {
    pub fn name(self) -> &'static str {
        match self {
            Pattern::SplitCash => "cash split to stay under the limit",
            Pattern::Circle => "money that came back",
            Pattern::PassThrough => "account that only passes money on",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub pattern: Pattern,
    /// Everyone involved, the cash desk left out.
    pub accounts: BTreeSet<usize>,
    pub transfers: Vec<Transfer>,
}

impl Finding {
    fn new(pattern: Pattern, mut transfers: Vec<Transfer>) -> Self {
        transfers.sort_by(|a, b| a.day.total_cmp(&b.day));
        let accounts = transfers
            .iter()
            .flat_map(|t| [t.from, t.to])
            .filter(|a| *a != CASH)
            .collect();
        Self {
            pattern,
            accounts,
            transfers,
        }
    }
}

pub struct Network {
    pub transfers: Vec<Transfer>,
    out: Vec<Vec<usize>>,
    into: Vec<Vec<usize>>,
}

impl Network {
    pub fn new(mut transfers: Vec<Transfer>) -> Self {
        transfers.sort_by(|a, b| a.day.total_cmp(&b.day));
        let n = transfers
            .iter()
            .map(|t| t.from.max(t.to) + 1)
            .max()
            .unwrap_or(0);
        let (mut out, mut into) = (vec![Vec::new(); n], vec![Vec::new(); n]);
        for (i, t) in transfers.iter().enumerate() {
            out[t.from].push(i);
            into[t.to].push(i);
        }
        Self {
            transfers,
            out,
            into,
        }
    }

    pub fn accounts(&self) -> usize {
        self.out.len().saturating_sub(1)
    }

    /// Cash paid in at 70 to 100% of the limit, at least four times within ten days, and never a sum
    /// above it, unless this account pays in cash of every size, as a shop does.
    pub fn split_cash(&self) -> Vec<Finding> {
        let mut out = Vec::new();
        for list in &self.into {
            let cash: Vec<Transfer> = list
                .iter()
                .map(|i| self.transfers[*i])
                .filter(|t| t.from == CASH)
                .collect();
            let near: Vec<Transfer> = cash
                .iter()
                .copied()
                .filter(|t| t.amount >= 0.7 * LIMIT && t.amount < LIMIT)
                .collect();
            let best = (0..near.len())
                .map(|i| {
                    near[i..]
                        .iter()
                        .take_while(|t| t.day - near[i].day <= 10.0)
                        .copied()
                        .collect::<Vec<_>>()
                })
                .max_by_key(Vec::len)
                .unwrap_or_default();
            // A busy shop also pays in more than the limit; someone hiding from it never does.
            let above = cash.iter().any(|t| t.amount >= LIMIT);
            if best.len() >= 4 && near.len() * 2 > cash.len() && !above {
                out.push(Finding::new(Pattern::SplitCash, best));
            }
        }
        out
    }

    /// Paths that return to their start: each step later than the last, all within 14 days, at most
    /// six steps, and each step passing on 80 to 100% of what came in.
    pub fn circles(&self) -> Vec<Finding> {
        let mut found: Vec<Finding> = Vec::new();
        for (i, first) in self.transfers.iter().enumerate() {
            if first.from == CASH || first.to == CASH || first.amount < 1000.0 {
                continue;
            }
            let mut path = vec![i];
            self.walk(first, &mut path, &mut found);
        }
        // The same round found from later starting points adds nothing.
        found.sort_by_key(|f| std::cmp::Reverse(f.transfers.len()));
        let mut kept: Vec<Finding> = Vec::new();
        for f in found {
            if !kept.iter().any(|k| f.accounts.is_subset(&k.accounts)) {
                kept.push(f);
            }
        }
        kept
    }

    fn walk(&self, first: &Transfer, path: &mut Vec<usize>, found: &mut Vec<Finding>) {
        let last = self.transfers[*path.last().expect("a path")];
        for next in &self.out[last.to] {
            let t = self.transfers[*next];
            let fits = t.day > last.day
                && t.day - first.day <= 14.0
                && t.amount <= last.amount
                && t.amount >= 0.8 * last.amount;
            if !fits || t.to == CASH {
                continue;
            }
            if t.to == first.from {
                // There and back between two people is a loan or a refund.
                if path.len() >= 2 {
                    let steps = path
                        .iter()
                        .chain([next])
                        .map(|i| self.transfers[*i])
                        .collect();
                    found.push(Finding::new(Pattern::Circle, steps));
                }
            } else if path.len() < 5
                && !path
                    .iter()
                    .any(|i| self.transfers[*i].from == t.to || self.transfers[*i].to == t.to)
            {
                path.push(*next);
                self.walk(first, path, found);
                path.pop();
            }
        }
    }

    /// Accounts where, at least three times, 85 to 100% of what came in from someone left again
    /// within two days, mostly for accounts the holder pays only then.
    pub fn pass_through(&self) -> Vec<Finding> {
        let mut out = Vec::new();
        for account in 1..self.out.len() {
            let mut used = BTreeSet::new();
            let mut steps = Vec::new();
            let mut rounds = 0;
            for i in &self.into[account] {
                let t = self.transfers[*i];
                if t.amount < 1000.0 {
                    continue;
                }
                let leaving: Vec<usize> = self.out[account]
                    .iter()
                    .copied()
                    .filter(|o| !used.contains(o))
                    // Groceries paid on the same day are not part of it.
                    .filter(|o| self.transfers[*o].amount >= 0.1 * t.amount)
                    .filter(|o| (0.0..=2.0).contains(&(self.transfers[*o].day - t.day)))
                    .collect();
                let sum: f64 = leaving.iter().map(|o| self.transfers[*o].amount).sum();
                if sum >= 0.85 * t.amount && sum <= t.amount {
                    rounds += 1;
                    steps.push(t);
                    steps.extend(leaving.iter().map(|o| self.transfers[*o]));
                    used.extend(leaving);
                }
            }
            let through: f64 = steps
                .iter()
                .filter(|t| t.to == account)
                .map(|t| t.amount)
                .sum();
            let all: f64 = self.into[account]
                .iter()
                .map(|i| self.transfers[*i].amount)
                .sum();
            let senders: BTreeSet<usize> = steps
                .iter()
                .filter(|t| t.to == account)
                .map(|t| t.from)
                .collect();
            if rounds >= 3 && senders.len() >= 3 && through >= 0.3 * all {
                out.push(Finding::new(Pattern::PassThrough, steps));
            }
        }
        out
    }

    pub fn findings(&self) -> Vec<Finding> {
        let mut all = self.split_cash();
        all.extend(self.circles());
        all.extend(self.pass_through());
        all
    }
}

/// What banks started with: every payment from the limit upwards is a warning.
pub fn simple_rule(transfers: &[Transfer]) -> BTreeSet<usize> {
    transfers
        .iter()
        .filter(|t| t.amount >= LIMIT)
        .flat_map(|t| [t.from, t.to])
        .filter(|a| *a != CASH)
        .collect()
}

/// One planted ring.
pub struct Ring {
    pub pattern: Pattern,
    pub accounts: BTreeSet<usize>,
}

/// 60 days of a small bank: salaries, rent, shops paying in their takings, friends, savings clubs that
/// collect and pay on, families lending in turns, and `rings` hidden rings.
pub fn generate(people: usize, rings: usize, seed: u64) -> (Vec<Transfer>, Vec<Ring>) {
    let mut rng = Rng::new(seed);
    let mut all = Vec::new();
    let shops = people / 25;
    let first_person = 1 + shops;
    let last = first_person + people;
    let person = |rng: &mut Rng| rng.range(first_person as i64, last as i64) as usize;
    let mut add = |from: usize, to: usize, amount: f64, day: f64| {
        all.push(Transfer {
            from,
            to,
            amount: (amount * 100.0).round() / 100.0,
            day,
        })
    };
    let sizes: Vec<f64> = (0..shops)
        .map(|_| (7.0 + rng.normal(0.0, 0.9)).exp())
        .collect();
    for (shop, size) in sizes.iter().enumerate().map(|(i, s)| (i + 1, *s)) {
        // Takings go to the bank every two or three days; a busy shop is often near the limit.
        let mut day = rng.f64() * 2.0;
        while day < 60.0 {
            add(CASH, shop, (size * rng.normal(2.5, 0.8)).max(100.0), day);
            day += 2.0 + rng.f64();
        }
        for month in 0..2 {
            add(
                shop,
                1 + (shop + 3) % shops,
                size * 4.0,
                30.0 * month as f64 + 9.0 + rng.f64() * 9.0,
            );
        }
    }
    for p in first_person..last {
        let salary = (7.8 + rng.normal(0.0, 0.35)).exp();
        let employer = 1 + rng.range(0, shops as i64) as usize;
        let landlord = person(&mut rng);
        for month in 0..2 {
            let start = 30.0 * month as f64;
            add(employer, p, salary, start + 0.5 + rng.f64());
            add(p, landlord, salary * 0.35, start + 2.0 + rng.f64() * 3.0);
            for _ in 0..8 {
                add(
                    p,
                    1 + rng.range(0, shops as i64) as usize,
                    (3.6 + rng.normal(0.0, 0.9)).exp(),
                    start + rng.f64() * 30.0,
                );
            }
            if rng.chance(0.3) {
                add(
                    p,
                    person(&mut rng),
                    (5.0 + rng.normal(0.0, 1.0)).exp(),
                    start + rng.f64() * 30.0,
                );
            }
        }
        // A car is sold, an inheritance arrives: large and innocent.
        if rng.chance(0.03) {
            add(
                person(&mut rng),
                p,
                8000.0 + 30_000.0 * rng.f64(),
                rng.f64() * 60.0,
            );
        }
        if rng.chance(0.02) {
            add(CASH, p, 2000.0 + 9000.0 * rng.f64(), rng.f64() * 60.0);
        }
    }
    for _ in 0..people / 100 {
        // A club trip: many small sums in, one large sum out. Looks like passing on.
        let treasurer = person(&mut rng);
        let start = rng.f64() * 40.0;
        for _ in 0..12 {
            add(person(&mut rng), treasurer, 150.0, start + rng.f64() * 7.0);
        }
        add(treasurer, 1, 1750.0, start + 8.0);
        // Friends lend and pay back.
        let (a, b) = (person(&mut rng), person(&mut rng));
        add(a, b, 1500.0, start);
        add(b, a, 1500.0, start + 6.0);
    }
    let mut hidden = Vec::new();
    for r in 0..rings {
        let mut members = BTreeSet::new();
        while members.len() < 6 {
            members.insert(person(&mut rng));
        }
        let mut m: Vec<usize> = members.into_iter().collect();
        rng.shuffle(&mut m);
        let start = 5.0 + rng.f64() * 40.0;
        let pattern = [Pattern::SplitCash, Pattern::Circle, Pattern::PassThrough][r % 3];
        let accounts = match pattern {
            Pattern::SplitCash => {
                let n = rng.range(4, 9);
                for i in 0..n {
                    add(
                        CASH,
                        m[0],
                        LIMIT * (0.8 + 0.19 * rng.f64()),
                        start + i as f64 * 1.1 + rng.f64() * 0.5,
                    );
                }
                add(
                    m[0],
                    m[1],
                    LIMIT * n as f64 * 0.8,
                    start + n as f64 * 1.1 + 2.0,
                );
                [m[0]].into()
            }
            Pattern::Circle => {
                let n = rng.range(3, 6) as usize;
                let (mut amount, mut day) = (4000.0 + 20_000.0 * rng.f64(), start);
                for i in 0..n {
                    add(m[i], m[(i + 1) % n], amount, day);
                    amount *= 0.9 + 0.1 * rng.f64();
                    day += 0.3 + 2.0 * rng.f64();
                }
                m[..n].iter().copied().collect()
            }
            Pattern::PassThrough => {
                for i in 0..rng.range(3, 6) as usize {
                    let (amount, day) = (1500.0 + 6000.0 * rng.f64(), start + 3.0 * i as f64);
                    add(m[1 + i % 4], m[0], amount, day);
                    let half = amount * (0.4 + 0.1 * rng.f64());
                    add(m[0], m[5], half, day + 0.2 + rng.f64());
                    add(m[0], CASH, amount * 0.94 - half, day + 0.3 + rng.f64());
                }
                [m[0]].into()
            }
        };
        hidden.push(Ring { pattern, accounts });
    }
    (all, hidden)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(from: usize, to: usize, amount: f64, day: f64) -> Transfer {
        Transfer {
            from,
            to,
            amount,
            day,
        }
    }

    #[test]
    fn a_circle_must_run_forward_in_time_and_keep_its_size() {
        let circle = |v: Vec<Transfer>| Network::new(v).circles().len();
        assert_eq!(
            circle(vec![
                t(1, 2, 5000.0, 1.0),
                t(2, 3, 4800.0, 2.0),
                t(3, 1, 4500.0, 3.0)
            ]),
            1
        );
        // The last step happened before the second one: no money can have gone round.
        assert_eq!(
            circle(vec![
                t(1, 2, 5000.0, 1.0),
                t(2, 3, 4800.0, 2.0),
                t(3, 1, 4500.0, 1.5)
            ]),
            0
        );
        assert_eq!(
            circle(vec![
                t(1, 2, 5000.0, 1.0),
                t(2, 3, 4800.0, 2.0),
                t(3, 1, 700.0, 3.0)
            ]),
            0
        );
        assert_eq!(
            circle(vec![t(1, 2, 5000.0, 1.0), t(2, 1, 5000.0, 6.0)]),
            0,
            "a loan paid back"
        );
        assert_eq!(
            circle(vec![
                t(1, 2, 5000.0, 1.0),
                t(2, 3, 4800.0, 2.0),
                t(3, 1, 4500.0, 40.0)
            ]),
            0
        );
    }

    #[test]
    fn cash_just_under_the_limit() {
        let split = |v: Vec<Transfer>| Network::new(v).split_cash().len();
        let days = |amounts: &[f64]| {
            amounts
                .iter()
                .enumerate()
                .map(|(i, a)| t(CASH, 1, *a, i as f64))
                .collect::<Vec<_>>()
        };
        assert_eq!(split(days(&[9500.0, 9800.0, 9100.0, 8700.0])), 1);
        assert_eq!(split(days(&[9500.0, 9800.0, 9100.0])), 0);
        // A shop with takings of every size.
        assert_eq!(
            split(days(&[
                9500.0, 4000.0, 9800.0, 6100.0, 9100.0, 5200.0, 8700.0, 3000.0, 2500.0
            ])),
            0
        );
        assert_eq!(
            split(days(&[10_500.0; 5])),
            0,
            "above the limit it is reported anyway"
        );
    }

    #[test]
    fn passing_on_needs_several_senders_and_most_of_the_money() {
        let round =
            |sender: usize, day: f64| vec![t(sender, 1, 3000.0, day), t(1, 9, 2850.0, day + 1.0)];
        let mut v: Vec<Transfer> = [round(2, 1.0), round(3, 5.0), round(4, 9.0)].concat();
        assert_eq!(Network::new(v.clone()).pass_through().len(), 1);
        v.push(t(5, 1, 30_000.0, 20.0));
        assert_eq!(
            Network::new(v).pass_through().len(),
            0,
            "a person with other income"
        );
        assert_eq!(
            Network::new([round(2, 1.0), round(2, 5.0), round(2, 9.0)].concat())
                .pass_through()
                .len(),
            0,
            "one sender"
        );
    }

    #[test]
    fn every_finding_can_be_followed_step_by_step() {
        let (transfers, _) = generate(1000, 9, 3);
        let net = Network::new(transfers.clone());
        for f in net.findings() {
            assert!(f.transfers.iter().all(|x| transfers.contains(x)));
            assert!(f.transfers.is_sorted_by(|a, b| a.day <= b.day));
            assert!(!f.accounts.contains(&CASH));
        }
    }
}
