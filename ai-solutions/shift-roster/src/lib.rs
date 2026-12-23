//! A week's shift roster that respects the rules and spreads hours fairly.
//!
//! Hard rules: people work only when available and only roles they are trained for, one shift a day,
//! at most six days and their contract hours, and never a closing shift followed by an opening one
//! (8 hours of rest). Within those rules, local search fills every slot it can and brings each
//! person's hours close to their contract, honouring morning/evening preferences where it costs nothing.

use czai::ml::Rng;

pub const DAYS: &[&str] = &["Thứ 2", "Thứ 3", "Thứ 4", "Thứ 5", "Thứ 6", "Thứ 7", "CN"];
pub const SHIFTS: &[(&str, u32)] = &[("Sáng 6–14", 8), ("Chiều 14–22", 8)];
pub const ROLES: &[&str] = &["barista", "cashier", "kitchen"];

#[derive(Clone, Debug)]
pub struct Person {
    pub name: &'static str,
    pub roles: &'static [usize],
    pub contract_hours: u32,
    pub unavailable: &'static [usize],
    /// Preferred shift (0 morning, 1 afternoon), if any.
    pub prefers: Option<usize>,
}

pub const STAFF: &[Person] = &[
    Person {
        name: "An",
        roles: &[0, 1],
        contract_hours: 40,
        unavailable: &[],
        prefers: Some(0),
    },
    Person {
        name: "Bình",
        roles: &[0],
        contract_hours: 40,
        unavailable: &[6],
        prefers: None,
    },
    Person {
        name: "Chi",
        roles: &[1],
        contract_hours: 32,
        unavailable: &[2],
        prefers: Some(1),
    },
    Person {
        name: "Dũng",
        roles: &[2],
        contract_hours: 40,
        unavailable: &[0],
        prefers: None,
    },
    Person {
        name: "Giang",
        roles: &[0, 2],
        contract_hours: 40,
        unavailable: &[],
        prefers: Some(1),
    },
    Person {
        name: "Hà",
        roles: &[1],
        contract_hours: 24,
        unavailable: &[1, 3],
        prefers: Some(0),
    },
    Person {
        name: "Khoa",
        roles: &[0],
        contract_hours: 32,
        unavailable: &[5],
        prefers: None,
    },
    Person {
        name: "Lan",
        roles: &[1, 2],
        contract_hours: 40,
        unavailable: &[4],
        prefers: None,
    },
    Person {
        name: "Minh",
        roles: &[0, 1],
        contract_hours: 24,
        unavailable: &[],
        prefers: Some(1),
    },
    Person {
        name: "Nga",
        roles: &[2],
        contract_hours: 32,
        unavailable: &[6],
        prefers: Some(0),
    },
    Person {
        name: "Phúc",
        roles: &[0, 1, 2],
        contract_hours: 40,
        unavailable: &[2],
        prefers: None,
    },
    Person {
        name: "Quân",
        roles: &[0, 1],
        contract_hours: 24,
        unavailable: &[0, 1],
        prefers: Some(1),
    },
];

/// People needed per role, per day and shift.
pub fn needs(day: usize, shift: usize) -> [u32; 3] {
    match (day, shift) {
        (0..=3, _) => [1, 1, 1],
        (4, 0) => [1, 1, 1],
        (4, _) => [2, 1, 1],
        (_, 0) => [2, 1, 1],
        _ => [2, 2, 1],
    }
}

/// Shifts the contracts can cover in a week, to compare with the slots before searching.
pub fn capacity() -> u32 {
    STAFF.iter().map(|p| p.contract_hours / 8).sum()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub day: usize,
    pub shift: usize,
    pub role: usize,
}

pub fn slots() -> Vec<Slot> {
    let mut out = Vec::new();
    for day in 0..DAYS.len() {
        for shift in 0..SHIFTS.len() {
            for (role, &n) in needs(day, shift).iter().enumerate() {
                for _ in 0..n {
                    out.push(Slot { day, shift, role });
                }
            }
        }
    }
    out
}

/// Who fills each slot (`None` = unfilled).
pub type Roster = Vec<Option<usize>>;

/// Hard-rule violations of a roster, in words. Empty means the roster is legal.
pub fn violations(slots: &[Slot], roster: &Roster) -> Vec<String> {
    let mut out = Vec::new();
    for (p, person) in STAFF.iter().enumerate() {
        let mine: Vec<&Slot> = slots
            .iter()
            .zip(roster)
            .filter(|(_, who)| **who == Some(p))
            .map(|(s, _)| s)
            .collect();
        for s in &mine {
            if person.unavailable.contains(&s.day) {
                out.push(format!(
                    "{} works on {}, when unavailable",
                    person.name, DAYS[s.day]
                ));
            }
            if !person.roles.contains(&s.role) {
                out.push(format!(
                    "{} works as {} without training",
                    person.name, ROLES[s.role]
                ));
            }
        }
        for (day, day_name) in DAYS.iter().enumerate() {
            if mine.iter().filter(|s| s.day == day).count() > 1 {
                out.push(format!("{} has two shifts on {day_name}", person.name));
            }
            let closes = mine
                .iter()
                .any(|s| s.day == day && s.shift == SHIFTS.len() - 1);
            let opens_next = mine.iter().any(|s| s.day == day + 1 && s.shift == 0);
            if closes && opens_next {
                out.push(format!(
                    "{} closes {day_name} and opens the next day",
                    person.name
                ));
            }
        }
        let days: std::collections::HashSet<usize> = mine.iter().map(|s| s.day).collect();
        if days.len() > 6 {
            out.push(format!("{} works 7 days", person.name));
        }
        let hours: u32 = mine.iter().map(|s| SHIFTS[s.shift].1).sum();
        if hours > person.contract_hours {
            out.push(format!(
                "{} works {hours} h, contract {} h",
                person.name, person.contract_hours
            ));
        }
    }
    out
}

fn allowed(slots: &[Slot], roster: &Roster, i: usize, p: usize) -> bool {
    let mut trial = roster.clone();
    trial[i] = Some(p);
    let person = &STAFF[p];
    let s = slots[i];
    person.roles.contains(&s.role)
        && !person.unavailable.contains(&s.day)
        && violations_of(slots, &trial, p).is_empty()
}

fn violations_of(slots: &[Slot], roster: &Roster, p: usize) -> Vec<String> {
    let name = STAFF[p].name;
    violations(slots, roster)
        .into_iter()
        .filter(|v| v.starts_with(name))
        .collect()
}

/// Cost: unfilled slots dominate; then squared distance from contract hours; then broken preferences.
pub fn cost(slots: &[Slot], roster: &Roster) -> f64 {
    let unfilled = roster.iter().filter(|r| r.is_none()).count() as f64;
    let mut fairness = 0.0;
    let mut preference = 0.0;
    for (p, person) in STAFF.iter().enumerate() {
        let hours: u32 = slots
            .iter()
            .zip(roster)
            .filter(|(_, w)| **w == Some(p))
            .map(|(s, _)| SHIFTS[s.shift].1)
            .sum();
        fairness += ((person.contract_hours as f64 - hours as f64) / 8.0).powi(2);
        if let Some(pref) = person.prefers {
            preference += slots
                .iter()
                .zip(roster)
                .filter(|(s, w)| **w == Some(p) && s.shift != pref)
                .count() as f64;
        }
    }
    1000.0 * unfilled + 10.0 * fairness + preference
}

/// Greedy start: hardest slots first (fewest people who could take them), least-loaded person.
pub fn greedy(slots: &[Slot]) -> Roster {
    let mut roster: Roster = vec![None; slots.len()];
    let mut order: Vec<usize> = (0..slots.len()).collect();
    order.sort_by_key(|&i| {
        STAFF
            .iter()
            .filter(|p| p.roles.contains(&slots[i].role) && !p.unavailable.contains(&slots[i].day))
            .count()
    });
    for i in order {
        let hours = |p: usize, r: &Roster| -> u32 {
            slots
                .iter()
                .zip(r)
                .filter(|(_, w)| **w == Some(p))
                .map(|(s, _)| SHIFTS[s.shift].1)
                .sum()
        };
        let best = (0..STAFF.len())
            .filter(|&p| allowed(slots, &roster, i, p))
            .min_by_key(|&p| hours(p, &roster) * 100 / STAFF[p].contract_hours);
        roster[i] = best;
    }
    roster
}

/// Local search: move a slot to someone else, or swap two people's slots; keep legal changes that
/// do not raise the cost (sideways moves let it escape plateaus).
pub fn improve(slots: &[Slot], mut roster: Roster, steps: usize, seed: u64) -> Roster {
    let mut rng = Rng::new(seed);
    let mut current = cost(slots, &roster);
    for _ in 0..steps {
        let mut trial = roster.clone();
        let i = rng.range(0, slots.len() as i64) as usize;
        if rng.chance(0.5) {
            let p = rng.range(0, STAFF.len() as i64) as usize;
            trial[i] = Some(p);
        } else {
            let j = rng.range(0, slots.len() as i64) as usize;
            if slots[i].role != slots[j].role {
                continue;
            }
            trial.swap(i, j);
        }
        if !violations(slots, &trial).is_empty() {
            continue;
        }
        let c = cost(slots, &trial);
        if c <= current {
            roster = trial;
            current = c;
        }
    }
    roster
}

pub fn hours(slots: &[Slot], roster: &Roster, p: usize) -> u32 {
    slots
        .iter()
        .zip(roster)
        .filter(|(_, w)| **w == Some(p))
        .map(|(s, _)| SHIFTS[s.shift].1)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_roster_breaks_no_hard_rule_and_fills_every_slot() {
        let s = slots();
        let r = improve(&s, greedy(&s), 20_000, 1);
        assert!(violations(&s, &r).is_empty(), "{:?}", violations(&s, &r));
        assert!(
            r.iter().all(Option::is_some),
            "{} unfilled",
            r.iter().filter(|x| x.is_none()).count()
        );
    }

    #[test]
    fn local_search_spreads_hours_more_fairly_than_greedy() {
        let s = slots();
        let g = greedy(&s);
        let r = improve(&s, g.clone(), 20_000, 1);
        assert!(
            cost(&s, &r) < cost(&s, &g),
            "{} vs {}",
            cost(&s, &r),
            cost(&s, &g)
        );
    }

    #[test]
    fn closing_then_opening_is_caught() {
        let s = slots();
        let mut r: Roster = vec![None; s.len()];
        let close_mon = s
            .iter()
            .position(|x| x.day == 0 && x.shift == 1 && x.role == 0)
            .unwrap();
        let open_tue = s
            .iter()
            .position(|x| x.day == 1 && x.shift == 0 && x.role == 0)
            .unwrap();
        r[close_mon] = Some(0);
        r[open_tue] = Some(0);
        assert!(violations(&s, &r).iter().any(|v| v.contains("closes")));
    }
}
