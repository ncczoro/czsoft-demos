//! Checks whether an automatic decision treats groups of people differently.
//!
//! Most tools print a ratio and leave the reader alone with it. With thirty applicants in a group, chance
//! alone breaks the four-fifths rule every other time. This audit says of every gap whether chance
//! explains it, and says "too few people to tell" when that is the truth.

use czai::ml::Rng;

#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    pub group: String,
    /// The system said yes: invited, approved, let through.
    pub chosen: bool,
    /// Whether yes was the right answer, if somebody knows.
    pub deserved: Option<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub name: String,
    pub people: usize,
    pub chosen: usize,
    pub rate: f64,
    /// Rate divided by the highest rate. Below 0.8 breaks the four-fifths rule.
    pub impact: f64,
    /// How often chance alone makes a gap this large between this group and all others.
    pub chance: f64,
    /// Of those who deserved a yes, how many got it; of the others, how many got one.
    pub found: Option<f64>,
    pub false_yes: Option<f64>,
    pub verdict: Verdict,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Verdict {
    /// Below four fifths, and chance does not explain it.
    Gap,
    /// Below four fifths, but chance does: watch it, collect more cases.
    MaybeChance,
    /// Even a gap twice as large could not be told from chance with so few people.
    TooFew,
    /// At least four fifths of the best rate.
    Fine,
}

pub const FOUR_FIFTHS: f64 = 0.8;
const SURE: f64 = 0.05;

fn ln_factorials(n: usize) -> Vec<f64> {
    let mut out = vec![0.0; n + 1];
    for i in 1..=n {
        out[i] = out[i - 1] + (i as f64).ln();
    }
    out
}

/// Fisher's exact test, two-sided: `a` of `n` chosen here, `b` of `m` there.
pub fn fisher(a: usize, n: usize, b: usize, m: usize) -> f64 {
    let f = ln_factorials(n + m);
    let k = a + b;
    let ln_choose = |n: usize, k: usize| f[n] - f[k] - f[n - k];
    let ln_p = |x: usize| ln_choose(n, x) + ln_choose(m, k - x) - ln_choose(n + m, k);
    let here = ln_p(a);
    let (low, high) = (k.saturating_sub(m), k.min(n));
    // Every table at least as unlikely as this one; the margin is for rounding.
    (low..=high)
        .map(ln_p)
        .filter(|p| *p <= here + 1e-7)
        .map(f64::exp)
        .sum::<f64>()
        .min(1.0)
}

/// Whether a true rate of 0.6 times the others' would usually show with this many people.
fn could_tell(n: usize, others: usize, rate: f64) -> bool {
    let low = rate * 0.6;
    let spread = (low * (1.0 - low) / n as f64 + rate * (1.0 - rate) / others as f64).sqrt();
    // Seen in at least half of all samples.
    rate - low > 1.96 * spread
}

pub fn audit(people: &[Person]) -> Vec<Group> {
    let mut names: Vec<&str> = people.iter().map(|p| p.group.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    let share = |list: Vec<&Person>| {
        (!list.is_empty())
            .then(|| list.iter().filter(|p| p.chosen).count() as f64 / list.len() as f64)
    };
    let mut groups: Vec<Group> = names
        .iter()
        .map(|name| {
            let own: Vec<&Person> = people.iter().filter(|p| p.group == *name).collect();
            let chosen = own.iter().filter(|p| p.chosen).count();
            Group {
                name: name.to_string(),
                people: own.len(),
                chosen,
                rate: chosen as f64 / own.len() as f64,
                impact: 1.0,
                chance: 1.0,
                found: share(
                    own.iter()
                        .copied()
                        .filter(|p| p.deserved == Some(true))
                        .collect(),
                ),
                false_yes: share(
                    own.iter()
                        .copied()
                        .filter(|p| p.deserved == Some(false))
                        .collect(),
                ),
                verdict: Verdict::Fine,
            }
        })
        .collect();
    let best = groups.iter().map(|g| g.rate).fold(0.0, f64::max);
    let all_chosen: usize = groups.iter().map(|g| g.chosen).sum();
    for g in &mut groups {
        g.impact = if best > 0.0 { g.rate / best } else { 1.0 };
        let (others, chosen) = (people.len() - g.people, all_chosen - g.chosen);
        if others > 0 {
            g.chance = fisher(g.chosen, g.people, chosen, others);
        }
    }
    // Asking about five groups gives chance five tries, so the bar is higher (Holm).
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by(|a, b| groups[*a].chance.total_cmp(&groups[*b].chance));
    let mut worst: f64 = 0.0;
    for (i, g) in order.iter().enumerate() {
        // With two groups both ask the same question.
        let tries = if groups.len() == 2 {
            1
        } else {
            groups.len() - i
        };
        worst = worst.max(groups[*g].chance * tries as f64).min(1.0);
        groups[*g].chance = worst;
    }
    for g in &mut groups {
        let others = people.len() - g.people;
        let rate = if others > 0 {
            (all_chosen - g.chosen) as f64 / others as f64
        } else {
            g.rate
        };
        g.verdict = match (g.impact < FOUR_FIFTHS, g.chance < SURE) {
            (true, true) if g.rate < rate => Verdict::Gap,
            _ if others > 0 && !could_tell(g.people, others, rate) => Verdict::TooFew,
            (true, _) => Verdict::MaybeChance,
            (false, _) => Verdict::Fine,
        };
    }
    groups
}

/// Two traits at once: women over fifty can be treated worse although women and people over fifty are not.
pub fn cross(a: &[String], b: &[String], chosen: &[bool]) -> Vec<Person> {
    a.iter()
        .zip(b)
        .zip(chosen)
        .map(|((a, b), c)| Person {
            group: format!("{a}, {b}"),
            chosen: *c,
            deserved: None,
        })
        .collect()
}

/// An invented employer: people per group, share chosen, and how much worse the last group is treated.
pub fn employer(rng: &mut Rng, sizes: &[usize], rate: f64, last: f64) -> Vec<Person> {
    let mut out = Vec::new();
    for (g, n) in sizes.iter().enumerate() {
        let r = if g + 1 == sizes.len() {
            rate * last
        } else {
            rate
        };
        for _ in 0..*n {
            out.push(Person {
                group: format!("group {}", (b'A' + g as u8) as char),
                chosen: rng.chance(r),
                deserved: None,
            });
        }
    }
    out
}

/// `group,chosen[,deserved]` with a header; yes/no, 1/0 or true/false.
pub fn from_csv(text: &str) -> Result<Vec<Person>, String> {
    let yes = |s: &str| match s.trim().to_ascii_lowercase().as_str() {
        "1" | "yes" | "true" => Some(true),
        "0" | "no" | "false" => Some(false),
        _ => None,
    };
    text.lines()
        .enumerate()
        .skip(1)
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| {
            let f: Vec<&str> = l.split(',').collect();
            let chosen = f
                .get(1)
                .and_then(|s| yes(s))
                .ok_or(format!("line {}: second column must be yes or no", i + 1))?;
            Ok(Person {
                group: f[0].trim().into(),
                chosen,
                deserved: f.get(2).and_then(|s| yes(s)),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(name: &str, people: usize, chosen: usize) -> Vec<Person> {
        (0..people)
            .map(|i| Person {
                group: name.into(),
                chosen: i < chosen,
                deserved: None,
            })
            .collect()
    }

    fn verdicts(p: &[Person]) -> Vec<Verdict> {
        audit(p).iter().map(|g| g.verdict).collect()
    }

    #[test]
    fn fisher_matches_the_tea_tasting_example() {
        // Fisher's own: 3 of 4 cups right against 1 of 4 gives 0.4857.
        assert!((fisher(3, 4, 1, 4) - 0.485_714).abs() < 1e-5);
        assert!((fisher(8, 10, 1, 10) - 0.005_477).abs() < 1e-5);
        assert!((fisher(5, 10, 5, 10) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_large_gap_among_many_people_is_a_gap() {
        // 60 of 100 against 30 of 100: half the rate.
        assert_eq!(
            verdicts(&[group("a", 100, 60), group("b", 100, 30)].concat()),
            [Verdict::Fine, Verdict::Gap]
        );
    }

    #[test]
    fn a_handful_of_people_proves_nothing() {
        // 1 of 4 against 50 of 100 breaks the four-fifths rule and means nothing.
        let g = audit(&[group("a", 100, 50), group("b", 4, 1)].concat());
        assert!(g[1].impact < FOUR_FIFTHS);
        assert_eq!(g[1].verdict, Verdict::TooFew);
    }

    #[test]
    fn a_gap_in_one_corner_is_found() {
        // Women and older people do as well as others, older women do not.
        let mut sex = Vec::new();
        let mut age = Vec::new();
        let mut chosen = Vec::new();
        for (s, a, n, k) in [
            ("man", "young", 200, 80),
            ("man", "old", 200, 110),
            ("woman", "young", 200, 110),
            ("woman", "old", 200, 40),
        ] {
            for i in 0..n {
                sex.push(s.to_string());
                age.push(a.to_string());
                chosen.push(i < k);
            }
        }
        let g = audit(&cross(&sex, &age, &chosen));
        assert_eq!(
            g.iter().find(|g| g.name == "woman, old").unwrap().verdict,
            Verdict::Gap
        );
        assert_eq!(
            g.iter().find(|g| g.name == "woman, young").unwrap().verdict,
            Verdict::Fine
        );
    }

    #[test]
    fn files_are_read_and_mistakes_named() {
        let p = from_csv("group,chosen,deserved\nA,1,yes\nB,no\n").unwrap();
        assert_eq!(
            (p[0].chosen, p[0].deserved, p[1].deserved),
            (true, Some(true), None)
        );
        assert_eq!(
            from_csv("group,chosen\nA,maybe").unwrap_err(),
            "line 2: second column must be yes or no"
        );
    }
}
