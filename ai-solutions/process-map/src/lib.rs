//! Draws how work really flows from the timestamps a system already keeps, and shows where cases
//! wait, go back, or skip a step that is required.
//!
//! The log needs three things per event: which case, what happened, when; a person's name if there is
//! one. The method is process mining: count what directly follows what, separate the usual paths from
//! the noise, and compare each case with the rules of the business.

use czai::ml::Rng;
use czai::stats::{median, quantile};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub case: String,
    pub activity: String,
    pub person: String,
    /// Hours since the start of the log.
    pub time: f64,
}

/// Reads "case,activity,person,hours" lines.
pub fn parse(csv: &str) -> Result<Vec<Event>, String> {
    csv.lines()
        .enumerate()
        .skip(1)
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(n, l)| {
            let cells: Vec<&str> = l.split(',').map(str::trim).collect();
            let [case, activity, person, time] = cells[..] else {
                return Err(format!(
                    "line {}: expected 4 columns, found {}",
                    n + 1,
                    cells.len()
                ));
            };
            let time = time
                .parse()
                .map_err(|_| format!("line {}: \"{time}\" is not a number of hours", n + 1))?;
            Ok(Event {
                case: case.into(),
                activity: activity.into(),
                person: person.into(),
                time,
            })
        })
        .collect()
}

/// Events of each case in order of time.
pub fn cases(events: &[Event]) -> BTreeMap<String, Vec<Event>> {
    let mut out: BTreeMap<String, Vec<Event>> = BTreeMap::new();
    for e in events {
        out.entry(e.case.clone()).or_default().push(e.clone());
    }
    for case in out.values_mut() {
        case.sort_by(|a, b| a.time.total_cmp(&b.time));
    }
    out
}

#[derive(Clone, Debug)]
pub struct Arrow {
    pub from: String,
    pub to: String,
    pub cases: usize,
    /// Hours between the two events, for a typical and a slow case.
    pub wait: f64,
    pub slow: f64,
    /// Close to 1 when `to` really follows `from`, around 0 when the order is accidental.
    pub dependency: f64,
    /// How often a case went back: from, to and from again, or the other way round.
    pub back: usize,
}

/// What directly follows what. Arrows seen in too few cases, or as often backwards, are noise.
pub fn arrows(cases: &BTreeMap<String, Vec<Event>>) -> Vec<Arrow> {
    let mut waits: BTreeMap<(String, String), Vec<f64>> = BTreeMap::new();
    for case in cases.values() {
        for pair in case.windows(2) {
            waits
                .entry((pair[0].activity.clone(), pair[1].activity.clone()))
                .or_default()
                .push(pair[1].time - pair[0].time);
        }
    }
    let mut loops: BTreeMap<(String, String), usize> = BTreeMap::new();
    for case in cases.values() {
        for three in case.windows(3) {
            let (a, b) = (&three[0].activity, &three[1].activity);
            if *a == three[2].activity && a != b {
                *loops.entry((a.clone(), b.clone())).or_default() += 1;
                *loops.entry((b.clone(), a.clone())).or_default() += 1;
            }
        }
    }
    let count = |a: &str, b: &str| waits.get(&(a.into(), b.into())).map_or(0, Vec::len) as f64;
    waits
        .iter()
        .map(|((from, to), w)| {
            let (ahead, back) = (count(from, to), count(to, from));
            let dependency = if from == to {
                ahead / (ahead + 1.0)
            } else {
                (ahead - back) / (ahead + back + 1.0)
            };
            Arrow {
                from: from.clone(),
                to: to.clone(),
                cases: w.len(),
                wait: median(w),
                slow: quantile(w, 0.9),
                dependency,
                back: loops.get(&(from.clone(), to.clone())).copied().unwrap_or(0),
            }
        })
        .collect()
}

/// The arrows worth drawing: seen in at least `share` of the cases, and either not just as often
/// backwards or part of a loop of rework.
pub fn main_flow(arrows: &[Arrow], cases: usize, share: f64) -> Vec<&Arrow> {
    let enough = |n: usize| n as f64 >= share * cases as f64;
    let mut out: Vec<&Arrow> = arrows
        .iter()
        .filter(|a| enough(a.cases) && (a.dependency > 0.5 || enough(a.back)))
        .collect();
    out.sort_by_key(|a| std::cmp::Reverse(a.cases));
    out
}

#[derive(Clone, Copy, Debug)]
pub enum Rule {
    /// The first must have happened before the second.
    Before(&'static str, &'static str),
    /// Two steps that one person may not both do.
    DifferentPeople(&'static str, &'static str),
    /// A step that should happen once.
    Once(&'static str),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Deviation {
    pub case: String,
    pub message: String,
}

pub fn deviations(cases: &BTreeMap<String, Vec<Event>>, rules: &[Rule]) -> Vec<Deviation> {
    let mut out = Vec::new();
    for (name, events) in cases {
        let first = |a: &str| events.iter().position(|e| e.activity == a);
        for rule in rules {
            let message = match *rule {
                Rule::Before(a, b) => match (first(a), first(b)) {
                    (None, Some(_)) => Some(format!("{b} without {a}")),
                    (Some(x), Some(y)) if y < x => Some(format!("{b} before {a}")),
                    _ => None,
                },
                Rule::DifferentPeople(a, b) => {
                    let people = |x: &str| -> BTreeSet<&str> {
                        events
                            .iter()
                            .filter(|e| e.activity == x && !e.person.is_empty())
                            .map(|e| e.person.as_str())
                            .collect()
                    };
                    people(a)
                        .intersection(&people(b))
                        .next()
                        .map(|p| format!("{p} did both {a} and {b}"))
                }
                Rule::Once(a) => {
                    let n = events.iter().filter(|e| e.activity == a).count();
                    (n > 1).then(|| format!("{a} {n} times"))
                }
            };
            if let Some(message) = message {
                out.push(Deviation {
                    case: name.clone(),
                    message,
                });
            }
        }
    }
    out
}

/// How much of all waiting time each arrow holds, with the person whose cases wait longest.
#[derive(Clone, Debug)]
pub struct Bottleneck {
    pub from: String,
    pub to: String,
    /// Share of all time in the log.
    pub share: f64,
    /// The person doing the second step whose cases wait far longer than the others', if any.
    pub person: Option<(String, f64, f64)>,
}

pub fn bottlenecks(cases: &BTreeMap<String, Vec<Event>>) -> Vec<Bottleneck> {
    let mut waits: BTreeMap<(String, String), Vec<(String, f64)>> = BTreeMap::new();
    let mut total = 0.0;
    for case in cases.values() {
        for pair in case.windows(2) {
            let wait = pair[1].time - pair[0].time;
            total += wait;
            waits
                .entry((pair[0].activity.clone(), pair[1].activity.clone()))
                .or_default()
                .push((pair[1].person.clone(), wait));
        }
    }
    let mut out: Vec<Bottleneck> = waits
        .into_iter()
        .map(|((from, to), w)| {
            let people: BTreeSet<&String> =
                w.iter().map(|(p, _)| p).filter(|p| !p.is_empty()).collect();
            let person = people
                .iter()
                .filter_map(|p| {
                    let (own, others): (Vec<_>, Vec<_>) = w.iter().partition(|(q, _)| q == *p);
                    let hours =
                        |v: Vec<&(String, f64)>| v.into_iter().map(|(_, h)| *h).collect::<Vec<_>>();
                    let (own, others) = (hours(own), hours(others));
                    let (a, b) = (median(&own), median(&others));
                    (own.len() >= 20 && others.len() >= 20 && a > 2.0 * b)
                        .then(|| (p.to_string(), a, b))
                })
                .max_by(|a, b| a.1.total_cmp(&b.1));
            Bottleneck {
                from,
                to,
                share: w.iter().map(|(_, h)| h).sum::<f64>() / total.max(1e-9),
                person,
            }
        })
        .collect();
    out.sort_by(|a, b| b.share.total_cmp(&a.share));
    out
}

/// The orders of steps that occur, most frequent first.
pub fn variants(cases: &BTreeMap<String, Vec<Event>>) -> Vec<(Vec<String>, usize)> {
    let mut seen: BTreeMap<Vec<String>, usize> = BTreeMap::new();
    for case in cases.values() {
        *seen
            .entry(case.iter().map(|e| e.activity.clone()).collect())
            .or_default() += 1;
    }
    let mut out: Vec<_> = seen.into_iter().collect();
    out.sort_by_key(|v| std::cmp::Reverse(v.1));
    out
}

// ---- A generated purchasing process ----------------------------------------------------------------

pub const STEPS: [&str; 6] = [
    "Request",
    "Approve",
    "Order",
    "Receive goods",
    "Check invoice",
    "Pay",
];

pub const RULES: [Rule; 6] = [
    Rule::Before("Approve", "Order"),
    Rule::Before("Receive goods", "Pay"),
    Rule::Before("Check invoice", "Pay"),
    Rule::DifferentPeople("Request", "Approve"),
    Rule::Once("Pay"),
    Rule::Once("Check invoice"),
];

/// Every arrow the generated process can take, apart from events keyed in at the wrong time.
pub const REAL: [(&str, &str); 9] = [
    ("Request", "Approve"),
    ("Approve", "Order"),
    ("Order", "Receive goods"),
    ("Receive goods", "Check invoice"),
    ("Check invoice", "Pay"),
    ("Request", "Order"),
    ("Check invoice", "Order"),
    ("Order", "Check invoice"),
    ("Pay", "Receive goods"),
];

/// What was planted in a generated log.
#[derive(Default)]
pub struct Planted {
    pub deviations: Vec<Deviation>,
}

/// A log of `n` purchases. Lan's invoice checks wait four times longer than her colleague's; a few
/// cases break a rule; `noise` is the share of cases with an event recorded at the wrong time.
pub fn generate(n: usize, noise: f64, seed: u64) -> (Vec<Event>, Planted) {
    let mut rng = Rng::new(seed);
    let mut events = Vec::new();
    let mut planted = Planted::default();
    let people = [
        &["Ana", "Ben", "Chi"][..],
        &["Dora", "Emil"],
        &["Farid", "Gail"],
        &["Hugo", "Ines"],
        &["Jonas", "Lan"],
        &["Mei"],
    ];
    let wait = |mean: f64, rng: &mut Rng| -(1.0 - rng.f64()).ln() * mean * 0.7 + mean * 0.3;
    for i in 0..n {
        let case = format!("P{:04}", i + 1);
        let mut plan: Vec<(&str, String)> = STEPS
            .iter()
            .zip(people)
            .map(|(s, p)| (*s, rng.pick(p).to_string()))
            .collect();
        let note = |planted: &mut Planted, m: String| {
            planted.deviations.push(Deviation {
                case: case.clone(),
                message: m,
            })
        };
        match rng.range(0, 100) {
            0..5 => {
                plan.remove(1);
                note(&mut planted, "Order without Approve".into());
            }
            5..9 => {
                plan.swap(3, 5);
                plan.swap(3, 4);
                // Order, Check invoice, Pay, Receive goods
                note(&mut planted, "Pay before Receive goods".into());
            }
            9..12 => {
                let who = plan[0].1.clone();
                plan[1].1.clone_from(&who);
                note(&mut planted, format!("{who} did both Request and Approve"));
            }
            12..20 => {
                // The price was wrong: back to the order, then a second check.
                let again = [plan[2].clone(), plan[4].clone()];
                plan.splice(5..5, again);
                note(&mut planted, "Check invoice 2 times".into());
            }
            _ => {}
        }
        let mut time = rng.f64() * 24.0 * 180.0;
        let start = events.len();
        for (step, person) in plan {
            time += match step {
                "Request" => 0.0,
                "Approve" => wait(9.0, &mut rng),
                "Order" => wait(5.0, &mut rng),
                "Receive goods" => wait(70.0, &mut rng),
                "Check invoice" if person == "Lan" => wait(96.0, &mut rng),
                "Check invoice" => wait(24.0, &mut rng),
                _ => wait(20.0, &mut rng),
            };
            events.push(Event {
                case: case.clone(),
                activity: step.into(),
                person,
                time,
            });
        }
        // An event keyed in late carries the wrong time and may change places with its neighbour.
        if rng.chance(noise) {
            let at = rng.range(start as i64, events.len() as i64 - 1) as usize;
            let (a, b) = (events[at].time, events[at + 1].time);
            (events[at].time, events[at + 1].time) = (b, a);
        }
    }
    (events, planted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log(lines: &[&str]) -> BTreeMap<String, Vec<Event>> {
        cases(&parse(&format!("case,activity,person,hours\n{}", lines.join("\n"))).unwrap())
    }

    #[test]
    fn rules_are_checked_case_by_case() {
        let c = log(&[
            "a,Request,Ana,0",
            "a,Order,Farid,5",
            "a,Pay,Mei,9",
            "b,Request,Ana,0",
            "b,Approve,Ana,1",
            "b,Order,Farid,2",
            "b,Pay,Mei,3",
            "b,Receive goods,Hugo,4",
            "b,Check invoice,Lan,5",
        ]);
        let found: Vec<String> = deviations(&c, &RULES)
            .into_iter()
            .map(|d| format!("{}: {}", d.case, d.message))
            .collect();
        assert_eq!(
            found,
            [
                "a: Order without Approve",
                "a: Pay without Receive goods",
                "a: Pay without Check invoice",
                "b: Pay before Receive goods",
                "b: Pay before Check invoice",
                "b: Ana did both Request and Approve",
            ]
        );
    }

    #[test]
    fn the_flow_survives_noise() {
        let (events, _) = generate(800, 0.1, 5);
        let c = cases(&events);
        let all = arrows(&c);
        let flow: Vec<(&str, &str)> = main_flow(&all, c.len(), 0.05)
            .iter()
            .map(|a| (a.from.as_str(), a.to.as_str()))
            .collect();
        for pair in STEPS.windows(2) {
            assert!(
                flow.contains(&(pair[0], pair[1])),
                "{pair:?} missing in {flow:?}"
            );
        }
        assert!(
            flow.contains(&("Check invoice", "Order")),
            "the rework loop is missing in {flow:?}"
        );
        assert!(flow.len() <= 9, "{flow:?}");
        assert!(
            all.len() > 15,
            "without the filter the picture is a tangle: {}",
            all.len()
        );
    }

    #[test]
    fn finds_who_the_work_waits_for() {
        let (events, _) = generate(800, 0.0, 6);
        let b = bottlenecks(&cases(&events));
        let check = b
            .iter()
            .find(|b| b.to == "Check invoice" && b.from == "Receive goods")
            .unwrap();
        assert_eq!(check.person.as_ref().unwrap().0, "Lan");
        assert!((b.iter().map(|b| b.share).sum::<f64>() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn planted_deviations_are_all_found_and_nothing_else_without_noise() {
        let (events, planted) = generate(1000, 0.0, 7);
        let found = deviations(&cases(&events), &RULES);
        assert_eq!(found.len(), planted.deviations.len());
        assert!(planted.deviations.iter().all(|p| found.contains(p)));
    }

    #[test]
    fn bad_lines_are_named() {
        assert!(parse("h\na,b,c").unwrap_err().contains("line 2"));
        assert!(parse("h\na,b,c,soon").unwrap_err().contains("not a number"));
        assert!(cases(&parse("h\n").unwrap()).is_empty());
    }
}
