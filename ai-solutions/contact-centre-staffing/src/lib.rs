//! How many people should answer calls and chats, half hour by half hour?
//!
//! Three steps: forecast the contacts, turn them into the number of people that keeps the promised
//! waiting time (the Erlang C formula), and cover that need with shifts. A simulation of the finished
//! plan checks the formula, because a mean is not enough: planning for the average leaves long queues.

use czai::ml::Rng;
use czai::stats::mean;

/// Half hours from 08:00 to 20:00.
pub const SLOTS: usize = 24;
const SECONDS: f64 = 1800.0;

/// contacts[day][slot]; day 0 is a Monday.
pub type History = Vec<[f64; SLOTS]>;

/// Weeks of contacts with a daily shape, a weekly rhythm, slow growth and bad days.
pub fn generate(days: usize, seed: u64) -> History {
    let mut rng = Rng::new(seed);
    let week = [1.25, 1.05, 1.0, 0.98, 1.02, 0.6, 0.45];
    let size = 40.0 + 30.0 * rng.f64();
    (0..days)
        .map(|d| {
            let day =
                size * week[d % 7] * (1.0 + 0.0015 * d as f64) * rng.normal(1.0, 0.07).max(0.5);
            // An outage or a wrong invoice run: a day with far more calls.
            let day = if rng.chance(0.015) { day * 1.8 } else { day };
            std::array::from_fn(|s| {
                let x = s as f64;
                let shape = 0.35
                    + (-((x - 5.0) / 3.0).powi(2)).exp()
                    + 0.75 * (-((x - 13.0) / 4.0).powi(2)).exp();
                poisson(day * shape, &mut rng)
            })
        })
        .collect()
}

fn poisson(mean: f64, rng: &mut Rng) -> f64 {
    if mean > 50.0 {
        return rng.normal(mean, mean.sqrt()).round().max(0.0);
    }
    let (limit, mut k, mut p) = ((-mean).exp(), 0.0, rng.f64());
    while p > limit {
        k += 1.0;
        p *= rng.f64();
    }
    k
}

/// The next `days` days: recent level of each weekday times its usual shape over the day.
pub fn forecast(history: &[[f64; SLOTS]], days: usize) -> History {
    let total = |d: &[f64; SLOTS]| d.iter().sum::<f64>();
    (0..days)
        .map(|ahead| {
            let weekday = (history.len() + ahead) % 7;
            let same: Vec<&[f64; SLOTS]> = history.iter().skip(weekday).step_by(7).collect();
            let recent = &same[same.len().saturating_sub(8)..];
            // The median of recent weeks ignores a single bad day; newer weeks correct for growth.
            let mut levels: Vec<f64> = recent.iter().map(|d| total(d)).collect();
            levels.sort_by(f64::total_cmp);
            let middle = levels[levels.len() / 2];
            let calm: Vec<f64> = recent
                .iter()
                .rev()
                .take(3)
                .map(|d| total(d))
                .filter(|t| (t / middle - 1.0).abs() < 0.3)
                .collect();
            let level = if calm.is_empty() {
                middle
            } else {
                0.5 * middle + 0.5 * mean(&calm)
            };
            let all: f64 = recent.iter().map(|d| total(d)).sum::<f64>().max(1.0);
            std::array::from_fn(|s| level * recent.iter().map(|d| d[s]).sum::<f64>() / all)
        })
        .collect()
}

#[derive(Clone, Copy, Debug)]
pub struct Service {
    /// Seconds one contact takes, with the work after it.
    pub handling: f64,
    /// Answer `share` of the contacts within `seconds`.
    pub share: f64,
    pub seconds: f64,
    /// Nobody should be busy more than this share of the time.
    pub busy: f64,
    /// Share of paid time spent on breaks, training and illness.
    pub away: f64,
}

pub const PROMISE: Service = Service {
    handling: 300.0,
    share: 0.8,
    seconds: 20.0,
    busy: 0.85,
    away: 0.3,
};

/// The chance that a contact has to wait, by Erlang's formula.
pub fn erlang_c(people: usize, load: f64) -> f64 {
    if load <= 0.0 {
        return 0.0;
    }
    if people as f64 <= load {
        return 1.0;
    }
    // Erlang B by recursion, which does not overflow, then turned into C.
    let blocked = (1..=people).fold(1.0, |b, n| load * b / (n as f64 + load * b));
    let free = 1.0 - load / people as f64;
    blocked / (free + blocked * (1.0 - free))
}

/// Share of contacts answered in time with this many people.
pub fn answered(people: usize, contacts: f64, s: &Service) -> f64 {
    let load = contacts * s.handling / SECONDS;
    if people as f64 <= load {
        return 0.0;
    }
    1.0 - erlang_c(people, load) * (-(people as f64 - load) * s.seconds / s.handling).exp()
}

/// The fewest people that keep the promise and leave time to breathe.
pub fn needed(contacts: f64, s: &Service) -> usize {
    if contacts <= 0.0 {
        return 0;
    }
    let load = contacts * s.handling / SECONDS;
    (1..)
        .find(|n| answered(*n, contacts, s) >= s.share && load / *n as f64 <= s.busy)
        .unwrap_or(1)
}

/// What planning by the average gives: work divided by time, and a tenth on top.
pub fn by_average(contacts: f64, s: &Service) -> usize {
    (contacts * s.handling / SECONDS * 1.1).ceil() as usize
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shift {
    pub start: usize,
    /// Half hours from arrival to leaving.
    pub length: usize,
}

impl Shift {
    /// Eight hours of work around an unpaid hour's break, or four hours without one.
    pub const FULL: usize = 18;
    pub const PART: usize = 8;

    pub fn works(self, slot: usize) -> bool {
        let pause = self.length == Self::FULL && matches!(slot.wrapping_sub(self.start), 8 | 9);
        (self.start..self.start + self.length).contains(&slot) && !pause
    }

    pub fn paid_hours(self) -> f64 {
        if self.length == Self::FULL {
            8.0
        } else {
            self.length as f64 / 2.0
        }
    }
}

/// How many people take each shift so that every slot is covered. Greedy: always the shift that
/// fills most of the gap per paid hour; then every shift that turned out to be unnecessary goes.
pub fn shifts(need: &[usize; SLOTS], lengths: &[usize]) -> Vec<(Shift, usize)> {
    let mut plan: Vec<(Shift, usize)> = lengths
        .iter()
        .flat_map(|length| {
            (0..=SLOTS - length).map(|start| {
                (
                    Shift {
                        start,
                        length: *length,
                    },
                    0,
                )
            })
        })
        .collect();
    let gaps = |plan: &[(Shift, usize)]| -> [usize; SLOTS] {
        std::array::from_fn(|s| {
            let have: usize = plan
                .iter()
                .filter(|(shift, _)| shift.works(s))
                .map(|(_, n)| n)
                .sum();
            need[s].saturating_sub(have)
        })
    };
    loop {
        let gap = gaps(&plan);
        if gap.iter().all(|g| *g == 0) {
            break;
        }
        // Deep gaps count more.
        let gain = |shift: Shift| {
            let filled: usize = (0..SLOTS)
                .filter(|s| shift.works(*s))
                .map(|s| gap[s] * gap[s])
                .sum();
            filled as f64 / shift.paid_hours()
        };
        let best = (0..plan.len()).max_by(|a, b| gain(plan[*a].0).total_cmp(&gain(plan[*b].0)));
        plan[best.expect("a shift that fits the day")].1 += 1;
    }
    for i in 0..plan.len() {
        while plan[i].1 > 0 {
            plan[i].1 -= 1;
            if gaps(&plan).iter().any(|g| *g > 0) {
                plan[i].1 += 1;
                break;
            }
        }
    }
    plan.retain(|(_, n)| *n > 0);
    plan.sort_by_key(|(shift, _)| shift.start);
    plan
}

/// Plays the day second by second with random arrivals; returns the share answered in time.
pub fn simulate(
    contacts: &[f64; SLOTS],
    people: &[usize; SLOTS],
    s: &Service,
    rng: &mut Rng,
) -> (usize, usize) {
    let draw = |mean: f64, rng: &mut Rng| -(1.0 - rng.f64()).ln() * mean;
    // When each person is free again; people change with the slot.
    let mut free: Vec<f64> = Vec::new();
    let (mut good, mut all) = (0, 0);
    let mut time = 0.0;
    for slot in 0..SLOTS {
        let start = slot as f64 * SECONDS;
        free.sort_by(f64::total_cmp);
        // The first to finish leave; those still busy finish their contact.
        free.resize(people[slot], start);
        for f in &mut free {
            *f = f.max(start - SECONDS);
        }
        if contacts[slot] <= 0.0 {
            continue;
        }
        time = f64::max(time, start);
        loop {
            time += draw(SECONDS / contacts[slot], rng);
            if time >= start + SECONDS {
                break;
            }
            all += 1;
            let Some(next) = free.iter_mut().min_by(|a, b| a.total_cmp(b)) else {
                continue;
            };
            let begin = next.max(time);
            good += usize::from(begin - time <= s.seconds);
            *next = begin + draw(s.handling, rng);
        }
    }
    (good, all)
}

/// Mean of |actual - forecast| over the mean contacts.
pub fn error(actual: &[[f64; SLOTS]], predicted: &[[f64; SLOTS]]) -> f64 {
    let pairs = actual.iter().flatten().zip(predicted.iter().flatten());
    let (off, sum) = pairs.fold((0.0, 0.0), |(o, s), (a, p)| (o + (a - p).abs(), s + a));
    off / sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erlang_c_matches_the_tables() {
        // Load 10 erlang: 11 people wait 68.2%, 14 people 17.4%.
        assert!((erlang_c(11, 10.0) - 0.682).abs() < 0.001);
        assert!((erlang_c(14, 10.0) - 0.174).abs() < 0.001);
        assert_eq!(erlang_c(5, 10.0), 1.0);
        assert_eq!((needed(0.0, &PROMISE), erlang_c(3, 0.0)), (0, 0.0));
    }

    #[test]
    fn a_simulation_agrees_with_the_formula() {
        let mut rng = Rng::new(3);
        for contacts in [20.0, 60.0, 120.0] {
            let people = needed(contacts, &PROMISE);
            let (mut good, mut all) = (0, 0);
            for _ in 0..60 {
                let (g, a) = simulate(&[contacts; SLOTS], &[people; SLOTS], &PROMISE, &mut rng);
                good += g;
                all += a;
            }
            let share = good as f64 / all as f64;
            assert!(
                (share - answered(people, contacts, &PROMISE)).abs() < 0.03,
                "{contacts}: {share}"
            );
        }
    }

    #[test]
    fn one_person_fewer_would_break_the_promise() {
        for contacts in [5.0, 33.0, 80.0] {
            let n = needed(contacts, &PROMISE);
            let load = contacts * PROMISE.handling / 1800.0;
            assert!(answered(n, contacts, &PROMISE) >= 0.8);
            assert!(
                answered(n - 1, contacts, &PROMISE) < 0.8 || load / (n - 1) as f64 > PROMISE.busy
            );
        }
    }

    #[test]
    fn shifts_cover_every_half_hour() {
        let history = generate(70, 1);
        for day in forecast(&history, 7) {
            let need: [usize; SLOTS] = std::array::from_fn(|s| needed(day[s], &PROMISE));
            for lengths in [&[Shift::FULL][..], &[Shift::FULL, Shift::PART]] {
                let plan = shifts(&need, lengths);
                for (s, wanted) in need.iter().enumerate() {
                    let on = plan.iter().filter(|(shift, _)| shift.works(s));
                    assert!(on.map(|(_, n)| n).sum::<usize>() >= *wanted, "slot {s}");
                }
            }
        }
        let day = Shift {
            start: 0,
            length: Shift::FULL,
        };
        assert_eq!(
            (0..SLOTS).filter(|s| day.works(*s)).count() as f64 / 2.0,
            day.paid_hours()
        );
    }

    #[test]
    fn a_bad_day_does_not_move_the_forecast() {
        let mut history = vec![[10.0; SLOTS]; 56];
        history[50] = [40.0; SLOTS];
        let next = forecast(&history, 7);
        assert!(next.iter().flatten().all(|c| (c - 10.0).abs() < 1.0));
    }
}
