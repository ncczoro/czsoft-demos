//! Finds the change that most likely broke a service, and writes the first report about it.
//!
//! When an alarm rings, most teams look at the newest change first. This program ranks all recent changes
//! by when they went live, how near they are to the failing service, and whether the error mentions what
//! they touched. A language model then picks among the first three and writes the summary; a sentence with
//! a number or a service that is not in the events is replaced by a plain one from the program.

use czai::llm::{self, Error, Llm};
use czai::ml::Rng;
use czai::text::{numbers_in, words};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet, VecDeque};

#[derive(Clone, Debug)]
pub struct Event {
    pub id: String,
    /// Minutes since midnight.
    pub at: i64,
    pub service: String,
    pub what: Kind,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Change,
    Error,
    Metric,
}

/// Who calls whom.
#[derive(Clone, Default)]
pub struct Map(pub BTreeMap<String, Vec<String>>);

impl Map {
    /// Steps from a failing service down to one it depends on; `None` when it does not.
    pub fn distance(&self, from: &str, to: &str) -> Option<usize> {
        let mut seen = HashSet::from([from.to_string()]);
        let mut queue = VecDeque::from([(from.to_string(), 0)]);
        while let Some((s, d)) = queue.pop_front() {
            if s == to {
                return Some(d);
            }
            for n in self.0.get(&s).into_iter().flatten() {
                if seen.insert(n.clone()) {
                    queue.push_back((n.clone(), d + 1));
                }
            }
        }
        None
    }
}

#[derive(Clone, Debug)]
pub struct Suspect {
    pub event: Event,
    pub score: f64,
    pub why: Vec<String>,
}

/// Words that say what a change touched, without the ones every change has.
fn telling(text: &str) -> HashSet<String> {
    const COMMON: [&str; 30] = [
        "the", "to", "of", "in", "for", "and", "a", "on", "from", "with", "set", "deploy",
        "deployed", "version", "change", "changed", "config", "new", "update", "updated", "error",
        "failed", "at", "is", "by", "after", "service", "was", "up", "not",
    ];
    words(text)
        .into_iter()
        .filter(|w| {
            w.len() > 2 && !COMMON.contains(&w.as_str()) && !w.bytes().all(|b| b.is_ascii_digit())
        })
        .collect()
}

/// All changes before the first error, most likely cause first.
pub fn rank(events: &[Event], map: &Map) -> Vec<Suspect> {
    let errors: Vec<&Event> = events.iter().filter(|e| e.what == Kind::Error).collect();
    let Some(start) = errors.iter().map(|e| e.at).min() else {
        return vec![];
    };
    let failing: HashSet<&str> = errors.iter().map(|e| e.service.as_str()).collect();
    let said: HashSet<String> = errors.iter().flat_map(|e| telling(&e.text)).collect();
    let mut out: Vec<Suspect> = events
        .iter()
        .filter(|e| e.what == Kind::Change && e.at <= start)
        .map(|e| {
            let mut why = Vec::new();
            let before = start - e.at;
            // Most faults show within the hour; some only when load comes or a cache runs out.
            let mut score =
                3.0 * (-(before as f64) / 45.0).exp() + 1.0 * (-(before as f64) / 400.0).exp();
            why.push(format!("live {before} min before the first error"));
            let steps: Vec<usize> = failing
                .iter()
                .filter_map(|f| map.distance(f, &e.service))
                .collect();
            // Something that all failing services depend on explains more than something one of them uses.
            let shared = steps.len() as f64 / failing.len() as f64;
            match steps.iter().min() {
                Some(d) => {
                    score += 2.5 * shared / (1.0 + 0.4 * *d as f64);
                    why.push(if *d == 0 {
                        "in a failing service".into()
                    } else {
                        format!(
                            "{d} step{} below, used by {} of {} failing services",
                            if *d == 1 { "" } else { "s" },
                            steps.len(),
                            failing.len()
                        )
                    });
                }
                None => score -= 2.0,
            }
            let mut both: Vec<String> = telling(&e.text).intersection(&said).cloned().collect();
            both.sort();
            if !both.is_empty() {
                score += 1.6 * (both.len() as f64).min(3.0).sqrt();
                why.push(format!("the errors mention {}", both.join(", ")));
            }
            Suspect {
                event: e.clone(),
                score,
                why,
            }
        })
        .collect();
    out.sort_by(|a, b| b.score.total_cmp(&a.score));
    out
}

pub fn clock(at: i64) -> String {
    format!("{:02}:{:02}", at / 60, at % 60)
}

/// Whether a sentence stays with the events: every number and every service in it must be there,
/// and it must be about `subject`.
pub fn supported(text: &str, events: &[Event], subject: &str) -> bool {
    let source: String = events
        .iter()
        .map(|e| format!("{} {} {} {}\n", clock(e.at), e.service, e.text, e.id))
        .collect();
    let known = numbers_in(&source);
    let services: HashSet<&str> = events.iter().map(|e| e.service.as_str()).collect();
    // Services of the shop that had no part in this outage.
    let strangers = shop()
        .0
        .into_iter()
        .flat_map(|(a, b)| b.into_iter().chain([a]))
        .filter(|s| !services.contains(s.as_str()) && s.contains('-'))
        .any(|s| text.contains(&s));
    text.contains(subject) && !strangers && numbers_in(text).iter().all(|n| known.contains(n))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub failing: String,
    pub cause: String,
    pub first_step: String,
    /// The change the report blames.
    pub blamed: String,
    /// Sentences of the model that said more than the events; code wrote these instead.
    pub replaced: usize,
}

/// The model chooses among the first three suspects and writes three sentences. Those that do not hold are replaced.
pub fn report(llm: &dyn Llm, events: &[Event], suspects: &[Suspect]) -> Result<Report, Error> {
    let top = &suspects[..suspects.len().min(3)];
    let first = events
        .iter()
        .find(|e| e.what == Kind::Error)
        .expect("an outage has an error");
    let string = json!({"type": "string", "maxLength": 200});
    let schema = json!({
        "type": "object",
        "properties": {
            "a_failing": string,
            "b_cause_event": {"type": "string", "enum": top.iter().map(|s| s.event.id.clone()).collect::<Vec<_>>()},
            "c_cause": string,
            "d_first_step": string,
        },
        "required": ["a_failing", "b_cause_event", "c_cause", "d_first_step"],
        "additionalProperties": false,
    });
    let list: String = events
        .iter()
        .map(|e| format!("{} {} {}: {}\n", e.id, clock(e.at), e.service, e.text))
        .collect();
    let causes: String = top
        .iter()
        .map(|s| {
            format!(
                "- {} {}: {} ({})\n",
                s.event.id,
                s.event.service,
                s.event.text,
                s.why.join("; ")
            )
        })
        .collect();
    let user = format!(
        "Events of an outage:\n{list}\nPossible causes, the most likely first:\n{causes}\n\
         a_failing: one sentence: which services fail since when, and with what message.\n\
         b_cause_event: the change that explains the message best.\n\
         c_cause: one sentence: what was changed in which service, when, and how that leads to the message.\n\
         d_first_step: one sentence: what to undo or check first, in which service.\n\
         Use only times, numbers and services from the events."
    );
    let v: Value = match llm::ask_json(
        llm,
        "You write the first summary of a technical outage for the people on call.",
        &user,
        &schema,
    ) {
        Ok(v) => v,
        Err(Error::Invalid(_)) => Value::Null,
        Err(e) => return Err(e),
    };
    let cause = top
        .iter()
        .find(|s| s.event.id == v["b_cause_event"])
        .unwrap_or(&top[0])
        .event
        .clone();
    let mut replaced = 0;
    let mut keep = |key: &str, subject: &str, instead: String| {
        let text = v[key].as_str().unwrap_or_default().trim();
        if supported(text, events, subject) {
            return text.to_string();
        }
        replaced += 1;
        instead
    };
    let failing = keep(
        "a_failing",
        &first.service,
        format!(
            "Since {} {} reports: {}.",
            clock(first.at),
            first.service,
            first.text
        ),
    );
    let why = keep(
        "c_cause",
        &cause.service,
        format!(
            "At {} in {}: {}.",
            clock(cause.at),
            cause.service,
            cause.text
        ),
    );
    let first_step = keep(
        "d_first_step",
        &cause.service,
        format!(
            "Undo the change of {} in {}.",
            clock(cause.at),
            cause.service
        ),
    );
    Ok(Report {
        failing,
        cause: why,
        first_step,
        blamed: cause.id,
        replaced,
    })
}

/// An invented shop with its services.
pub fn shop() -> Map {
    let calls: [(&str, &[&str]); 12] = [
        ("web", &["cart", "search", "account"]),
        ("app", &["cart", "search", "account"]),
        ("cart", &["pricing", "stock", "checkout"]),
        ("checkout", &["payments", "orders", "mail"]),
        ("search", &["catalog"]),
        ("account", &["users-db", "mail"]),
        ("pricing", &["catalog", "redis"]),
        ("stock", &["orders-db"]),
        ("orders", &["orders-db", "queue"]),
        ("payments", &["bank-gateway", "redis"]),
        ("catalog", &["catalog-db"]),
        ("mail", &["queue"]),
    ];
    Map(calls
        .iter()
        .map(|(a, b)| (a.to_string(), b.iter().map(|s| s.to_string()).collect()))
        .collect())
}

/// What a kind of change breaks, and how the services above report it.
const FAULTS: [(&str, &str, &str); 8] = [
    (
        "pool size lowered to {n} connections",
        "timeout waiting for a connection from the pool of {s}",
        "waiting connections at {n}",
    ),
    (
        "certificate for {s} replaced",
        "TLS handshake with {s} failed: certificate not trusted",
        "handshake errors at {n} per minute",
    ),
    (
        "index dropped to speed up writes",
        "query on {s} cancelled after 30 s",
        "slow queries at {n} per minute",
    ),
    (
        "memory limit set to {n} MB",
        "{s} restarted: out of memory",
        "restarts at {n} in ten minutes",
    ),
    (
        "field currency renamed in the answer",
        "cannot read field currency in the answer of {s}",
        "failed requests at {n} per minute",
    ),
    (
        "rate limit lowered to {n} requests per second",
        "{s} answered 429, too many requests",
        "refused requests at {n} per minute",
    ),
    (
        "cache lifetime set to {n} s",
        "{s} overloaded, request took 12 s",
        "load at {n}%",
    ),
    (
        "firewall rules tightened",
        "connection to {s} refused",
        "refused connections at {n} per minute",
    ),
];

/// Harmless things that happen all day.
const NOISE: [&str; 8] = [
    "new text on the start page",
    "log format changed",
    "library for dates updated",
    "translation for Italian added",
    "dashboard colours changed",
    "unused feature flag removed",
    "test data cleaned up",
    "icon set updated",
];

pub struct Incident {
    pub events: Vec<Event>,
    /// The change that did it.
    pub cause: String,
}

/// An invented outage: one harmful change among harmless ones, some of them later than the culprit.
pub fn incident(rng: &mut Rng) -> Incident {
    let map = shop();
    let mut services: Vec<String> = map
        .0
        .keys()
        .cloned()
        .chain(map.0.values().flatten().cloned())
        .collect();
    services.sort();
    services.dedup();
    let broken = loop {
        let s = rng.pick(&services).clone();
        if s != "web" && s != "app" {
            break s;
        }
    };
    let (change, error, metric) = *rng.pick(&FAULTS);
    let n = rng.range(5, 90);
    let fill = |t: &str| t.replace("{s}", &broken).replace("{n}", &n.to_string());
    let live = rng.range(360, 1_100);
    // Mostly at once, sometimes only with the evening's load.
    let delay = if rng.chance(0.7) {
        rng.range(1, 25)
    } else {
        rng.range(40, 240)
    };
    let start = live + delay;
    let mut raw = vec![(live, broken.clone(), Kind::Change, fill(change))];
    for _ in 0..rng.range(5, 10) {
        let s = rng.pick(&services).clone();
        raw.push((
            rng.range(start - 300, start),
            s,
            Kind::Change,
            rng.pick(&NOISE).to_string(),
        ));
    }
    // One change that looks as harmful, to a service that works.
    let other = rng.pick(&services).clone();
    if other != broken {
        let (c, ..) = *rng.pick(&FAULTS);
        raw.push((
            rng.range(start - 200, start),
            other.clone(),
            Kind::Change,
            c.replace("{s}", &other)
                .replace("{n}", &rng.range(5, 90).to_string()),
        ));
    }
    let above: Vec<String> = map
        .0
        .keys()
        .filter(|s| **s != broken && map.distance(s, &broken).is_some_and(|d| d <= 2))
        .cloned()
        .collect();
    raw.push((start + 1, broken.clone(), Kind::Metric, fill(metric)));
    let mut first = true;
    for s in above.iter().take(4) {
        // Services further up only see that the one below them fails.
        let near = map.distance(s, &broken) == Some(1);
        let text = if near && (first || rng.chance(0.6)) {
            fill(error)
        } else {
            "request failed, answer 503 from below".into()
        };
        first = first && !near;
        raw.push((start + rng.range(0, 6), s.clone(), Kind::Error, text));
    }
    if above.is_empty() {
        raw.push((start, broken.clone(), Kind::Error, fill(error)));
    }
    raw.sort_by_key(|r| r.0);
    let mut cause = String::new();
    let events = raw
        .into_iter()
        .enumerate()
        .map(|(i, (at, service, what, text))| {
            let id = format!("E{}", i + 1);
            if at == live && service == broken && what == Kind::Change && text == fill(change) {
                cause = id.clone();
            }
            Event {
                id,
                at,
                service,
                what,
                text,
            }
        })
        .collect();
    Incident { events, cause }
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn e(id: &str, at: i64, service: &str, what: Kind, text: &str) -> Event {
        Event {
            id: id.into(),
            at,
            service: service.into(),
            what,
            text: text.into(),
        }
    }

    fn outage() -> Vec<Event> {
        vec![
            e(
                "E1",
                600,
                "redis",
                Kind::Change,
                "memory limit set to 64 MB",
            ),
            e("E2", 612, "search", Kind::Change, "log format changed"),
            e(
                "E3",
                614,
                "payments",
                Kind::Error,
                "redis restarted: out of memory",
            ),
            e(
                "E4",
                615,
                "pricing",
                Kind::Error,
                "request failed, answer 503 from below",
            ),
        ]
    }

    #[test]
    fn the_newest_change_is_not_always_to_blame() {
        let s = rank(&outage(), &shop());
        assert_eq!(s[0].event.id, "E1");
        assert!(
            s[0].why.iter().any(|w| w.contains("memory"))
                && s[0].why.iter().any(|w| w.contains("2 of 2"))
        );
    }

    #[test]
    fn changes_after_the_first_error_are_not_the_cause() {
        let mut events = outage();
        events.push(e(
            "E5",
            616,
            "redis",
            Kind::Change,
            "memory limit set to 512 MB",
        ));
        assert!(rank(&events, &shop()).iter().all(|s| s.event.id != "E5"));
    }

    #[test]
    fn a_sentence_must_stay_with_the_events() {
        let ev = outage();
        assert!(supported(
            "At 10:00 the memory limit of redis was set to 64 MB.",
            &ev,
            "redis"
        ));
        // A number, a service or a subject that is not there.
        assert!(!supported(
            "The limit of redis was set to 32 MB.",
            &ev,
            "redis"
        ));
        assert!(!supported(
            "The redis change broke bank-gateway.",
            &ev,
            "redis"
        ));
        assert!(!supported("The search is down.", &ev, "payments"));
    }

    #[test]
    fn the_report_is_complete_even_when_the_model_makes_things_up() {
        let ev = outage();
        let llm = Scripted::new().json(json!({
            "a_failing": "Since 10:14 payments reports that redis runs out of memory.",
            "b_cause_event": "E1",
            "c_cause": "At 10:00 the limit of redis was lowered from 512 to 64 MB.",
            "d_first_step": "Restart everything.",
        }));
        let r = report(&llm, &ev, &rank(&ev, &shop())).unwrap();
        assert_eq!((r.replaced, r.blamed.as_str()), (2, "E1"));
        assert!(r.failing.starts_with("Since 10:14 payments"));
        assert_eq!(r.cause, "At 10:00 in redis: memory limit set to 64 MB.");
        assert_eq!(r.first_step, "Undo the change of 10:00 in redis.");
    }
}
