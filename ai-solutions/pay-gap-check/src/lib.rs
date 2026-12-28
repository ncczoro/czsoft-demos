//! Checks whether women and men are paid equally for work of equal value, the way the EU pay
//! transparency directive asks: per category of worker, on hourly pay.
//!
//! A raw difference says little. Per category, a regression explains hourly pay by reasons that are
//! allowed to count (experience, location, performance); what is left between women and men is the gap
//! that needs an answer. Categories too small to hide a person are never shown.

use czai::ml::{Ols, Rng};
use czai::stats::{mean, median, two_sided_p};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Person {
    pub category: String,
    pub woman: bool,
    /// Per month, in euros.
    pub salary: f64,
    pub hours_per_week: f64,
    pub years: f64,
    pub city: bool,
    /// 1 to 5.
    pub rating: f64,
}

impl Person {
    /// Pay for the same time, or part-time work would look like a gap.
    pub fn hourly(&self) -> f64 {
        self.salary * 12.0 / 52.0 / self.hours_per_week
    }
}

/// Above this the directive asks for reasons, and for a joint assessment if there are none.
pub const THRESHOLD: f64 = 0.05;
/// Fewer women or men than this in a category: no figure, it would tell people's pay.
pub const SMALLEST: usize = 6;

/// (men − women) / men, the way the directive defines the gap.
pub fn gap(women: &[f64], men: &[f64]) -> f64 {
    let m = mean(men);
    (m - mean(women)) / m
}

#[derive(Debug, PartialEq)]
pub enum Verdict {
    /// Too few people to publish or judge.
    TooSmall,
    /// Below 5% before any explanation.
    Fine,
    /// 5% or more, and the allowed reasons account for it.
    Explained,
    /// 5% or more is left, or likely left, after the allowed reasons.
    Open,
    /// The figures allow both. More data or a look at each person.
    Unclear,
}

#[derive(Debug)]
pub struct Row {
    pub category: String,
    pub women: usize,
    pub men: usize,
    pub raw: f64,
    /// Gap left at equal experience, place and rating, with the likely error in either direction.
    pub adjusted: f64,
    pub error: f64,
    pub p: f64,
    pub verdict: Verdict,
    /// What it costs a month to bring those paid too little up to the expected pay.
    pub cost: f64,
}

/// Allowed reasons, centred so that the figures stay well-behaved.
fn reasons(p: &Person) -> Vec<f64> {
    vec![
        1.0,
        p.years.min(25.0) - 8.0,
        f64::from(u8::from(p.city)),
        p.rating - 3.0,
    ]
}

pub fn check(people: &[Person]) -> Vec<Row> {
    let mut groups: BTreeMap<&str, Vec<&Person>> = BTreeMap::new();
    for p in people {
        groups.entry(&p.category).or_default().push(p);
    }
    groups
        .into_iter()
        .map(|(category, group)| row(category, &group))
        .collect()
}

fn row(category: &str, group: &[&Person]) -> Row {
    let pay = |woman: bool| {
        group
            .iter()
            .filter(|p| p.woman == woman)
            .map(|p| p.hourly())
            .collect::<Vec<_>>()
    };
    let (women, men) = (pay(true), pay(false));
    let empty = Row {
        category: category.into(),
        women: women.len(),
        men: men.len(),
        raw: 0.0,
        adjusted: 0.0,
        error: 0.0,
        p: 1.0,
        verdict: Verdict::TooSmall,
        cost: 0.0,
    };
    if women.len() < SMALLEST || men.len() < SMALLEST {
        return empty;
    }
    let raw = gap(&women, &men);
    let rows: Vec<Vec<f64>> = group
        .iter()
        .map(|p| {
            let mut r = reasons(p);
            r.push(f64::from(u8::from(p.woman)));
            r
        })
        .collect();
    let logs: Vec<f64> = group.iter().map(|p| p.hourly().ln()).collect();
    let Some(fit) = Ols::fit(&rows, &logs) else {
        return Row {
            raw,
            verdict: Verdict::Unclear,
            ..empty
        };
    };
    let (effect, error) = (fit.coefficients[4], fit.errors[4]);
    let adjusted = 1.0 - effect.exp();
    let p = two_sided_p(effect / error);
    let verdict = if raw.abs() < THRESHOLD && adjusted.abs() < THRESHOLD {
        Verdict::Fine
    } else if p < 0.05 && adjusted.abs() >= THRESHOLD * 0.6 {
        Verdict::Open
    } else if adjusted.abs() + 1.64 * error < THRESHOLD {
        Verdict::Explained
    } else {
        Verdict::Unclear
    };
    // Bring people of the lower-paid sex up to what the same reasons are worth for the other.
    let cost = if verdict == Verdict::Open {
        let lower = effect < 0.0;
        group
            .iter()
            .zip(&rows)
            .filter(|(p, _)| p.woman == lower)
            .map(|(p, r)| {
                let mut other = r.clone();
                other[4] = f64::from(u8::from(!lower));
                let fair = fit.predict(&other).exp() * p.hours_per_week * 52.0 / 12.0;
                (fair - p.salary).max(0.0)
            })
            .sum()
    } else {
        0.0
    };
    Row {
        raw,
        adjusted,
        error,
        p,
        verdict,
        cost,
        ..empty
    }
}

/// The figures every report must contain.
#[derive(Debug)]
pub struct Report {
    pub mean_gap: f64,
    pub median_gap: f64,
    /// Share of women in each quarter of pay, lowest first.
    pub quarters: [f64; 4],
}

pub fn report(people: &[Person]) -> Report {
    let pay = |woman: bool| {
        people
            .iter()
            .filter(|p| p.woman == woman)
            .map(Person::hourly)
            .collect::<Vec<_>>()
    };
    let (women, men) = (pay(true), pay(false));
    let mut sorted: Vec<&Person> = people.iter().collect();
    sorted.sort_by(|a, b| a.hourly().total_cmp(&b.hourly()));
    let n = sorted.len();
    let quarters = std::array::from_fn(|q| {
        let part = &sorted[q * n / 4..(q + 1) * n / 4];
        part.iter().filter(|p| p.woman).count() as f64 / part.len().max(1) as f64
    });
    Report {
        mean_gap: gap(&women, &men),
        median_gap: (median(&men) - median(&women)) / median(&men),
        quarters,
    }
}

/// How the pay of one generated category is made.
#[derive(Clone, Copy)]
pub struct Making {
    pub name: &'static str,
    pub base: f64,
    pub size: usize,
    pub share_women: f64,
    /// Women get this much less for the same experience, place and rating.
    pub unfair: f64,
    /// Men have been there this many years longer on average.
    pub seniority: f64,
}

pub const COMPANY: [Making; 6] = [
    Making {
        name: "Assembly",
        base: 2600.0,
        size: 180,
        share_women: 0.45,
        unfair: 0.0,
        seniority: 0.0,
    },
    Making {
        name: "Customer service",
        base: 2700.0,
        size: 90,
        share_women: 0.70,
        unfair: 0.0,
        seniority: 1.0,
    },
    Making {
        name: "Engineering",
        base: 4600.0,
        size: 120,
        share_women: 0.25,
        unfair: 0.08,
        seniority: 1.0,
    },
    Making {
        name: "Field sales",
        base: 3900.0,
        size: 60,
        share_women: 0.40,
        unfair: 0.0,
        seniority: 7.0,
    },
    Making {
        name: "Finance and people",
        base: 3800.0,
        size: 45,
        share_women: 0.60,
        unfair: 0.10,
        seniority: 2.0,
    },
    Making {
        name: "Management",
        base: 7800.0,
        size: 22,
        share_women: 0.20,
        unfair: 0.0,
        seniority: 3.0,
    },
];

pub fn generate(makings: &[Making], seed: u64) -> Vec<Person> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    for m in makings {
        for _ in 0..m.size {
            let woman = rng.chance(m.share_women);
            let years = (6.0 + rng.normal(0.0, 4.0) + if woman { 0.0 } else { m.seniority })
                .clamp(0.0, 30.0);
            let city = rng.chance(0.5);
            let rating = rng.range(2, 6) as f64;
            let hours = if rng.chance(if woman { 0.35 } else { 0.08 }) {
                20.0 + 5.0 * rng.range(0, 3) as f64
            } else {
                40.0
            };
            let log = m.base.ln()
                + 0.012 * years
                + if city { 0.06 } else { 0.0 }
                + 0.015 * (rating - 3.0)
                + rng.normal(0.0, 0.07);
            let full = log.exp() * if woman { 1.0 - m.unfair } else { 1.0 };
            out.push(Person {
                category: m.name.into(),
                woman,
                salary: (full * hours / 40.0).round(),
                hours_per_week: hours,
                years: years.round(),
                city,
                rating,
            });
        }
    }
    out
}

/// Reads "category,sex,salary,hours,years,city,rating" lines; sex is f or m, city yes or no.
pub fn parse(csv: &str) -> Result<Vec<Person>, String> {
    csv.lines()
        .enumerate()
        .skip(1)
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| {
            let c: Vec<&str> = l.split(',').map(str::trim).collect();
            let [category, sex, salary, hours, years, city, rating] = c[..] else {
                return Err(format!(
                    "line {}: expected 7 columns, found {}",
                    i + 1,
                    c.len()
                ));
            };
            let number = |s: &str| {
                s.parse::<f64>()
                    .map_err(|_| format!("line {}: \"{s}\" is not a number", i + 1))
            };
            let woman = match sex {
                "f" => true,
                "m" => false,
                _ => {
                    return Err(format!(
                        "line {}: sex must be f or m; compare others in person, not in a table",
                        i + 1
                    ));
                }
            };
            let hours_per_week = number(hours)?;
            if hours_per_week <= 0.0 {
                return Err(format!("line {}: hours must be above zero", i + 1));
            }
            Ok(Person {
                category: category.into(),
                woman,
                salary: number(salary)?,
                hours_per_week,
                years: number(years)?,
                city: city == "yes",
                rating: number(rating)?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(unfair: f64, seniority: f64, size: usize) -> [Making; 1] {
        [Making {
            name: "Test",
            base: 3000.0,
            size,
            share_women: 0.5,
            unfair,
            seniority,
        }]
    }

    #[test]
    fn part_time_is_not_a_gap() {
        let p = |woman, salary, hours| Person {
            category: "A".into(),
            woman,
            salary,
            hours_per_week: hours,
            years: 5.0,
            city: false,
            rating: 3.0,
        };
        let people = [p(true, 1500.0, 20.0), p(false, 3000.0, 40.0)];
        assert_eq!(people[0].hourly(), people[1].hourly());
        assert!(report(&people).mean_gap.abs() < 1e-9);
    }

    #[test]
    fn experience_explains_a_gap_and_unequal_pay_does_not() {
        let explained = check(&generate(&one(0.0, 9.0, 600), 1));
        assert!(explained[0].raw > 0.05, "{explained:?}");
        assert_eq!(explained[0].verdict, Verdict::Explained);
        let open = check(&generate(&one(0.10, 0.0, 600), 2));
        assert_eq!(open[0].verdict, Verdict::Open);
        assert!((open[0].adjusted - 0.10).abs() < 0.02, "{open:?}");
        assert!(open[0].cost > 0.0);
    }

    #[test]
    fn a_gap_against_men_counts_as_well() {
        let r = check(&generate(&one(-0.10, 0.0, 600), 3));
        assert_eq!(r[0].verdict, Verdict::Open);
        assert!(r[0].adjusted < -0.05 && r[0].cost > 0.0);
    }

    #[test]
    fn small_groups_are_not_shown() {
        let r = &check(&generate(&one(0.2, 0.0, 9), 4))[0];
        assert_eq!(
            (r.verdict == Verdict::TooSmall, r.raw, r.adjusted),
            (true, 0.0, 0.0)
        );
    }

    #[test]
    fn raising_pay_by_the_stated_cost_closes_the_gap() {
        let mut people = generate(&one(0.10, 0.0, 600), 5);
        let before = check(&people);
        for p in people.iter_mut().filter(|p| p.woman) {
            p.salary /= 1.0 - before[0].adjusted;
        }
        let after = check(&people);
        assert!(after[0].adjusted.abs() < 1e-3, "{after:?}");
    }

    #[test]
    fn unreadable_lines_are_named() {
        assert!(
            parse("h\nA,f,3000,40,5,yes")
                .unwrap_err()
                .contains("line 2")
        );
        assert!(parse("h\nA,x,3000,40,5,yes,3").unwrap_err().contains("sex"));
        assert!(
            parse("h\nA,f,3000,0,5,yes,3")
                .unwrap_err()
                .contains("hours")
        );
        assert_eq!(parse("h\nA,f,3000,40,5,yes,3\n").unwrap().len(), 1);
    }
}
