//! Finds rules that contradict each other in a company's own documents.
//!
//! A language model reads one document at a time and copies the figures for a fixed list of topics,
//! each with the words that say it. Code checks the words, brings units together and compares the
//! figures across documents. The model never sees two documents side by side and never judges.

use czai::llm::{self, Error, Llm};
use czai::text::{contains_quote, fold, numbers_in, words};
use serde_json::{Value, json};

pub struct Topic {
    pub id: &'static str,
    pub about: &'static str,
}

pub const TOPICS: [Topic; 12] = [
    Topic {
        id: "abroad",
        about: "days a year one may work from another country",
    },
    Topic {
        id: "carry_over",
        about: "days of unused leave that move to the next year",
    },
    Topic {
        id: "claim_deadline",
        about: "time to hand in an expense claim after the trip or purchase",
    },
    Topic {
        id: "hotel",
        about: "highest price of a hotel night",
    },
    Topic {
        id: "leave_notice",
        about: "how long before the holiday leave must be requested",
    },
    Topic {
        id: "lock",
        about: "time after which an unused screen locks",
    },
    Topic {
        id: "meals",
        about: "allowance for meals per day of travel",
    },
    Topic {
        id: "password",
        about: "least number of characters in a password",
    },
    Topic {
        id: "purchase",
        about: "amount from which a purchase needs a manager's approval",
    },
    Topic {
        id: "receipt",
        about: "amount from which a receipt is required",
    },
    Topic {
        id: "remote",
        about: "days a week one may work from home",
    },
    Topic {
        id: "sick_note",
        about: "day of illness from which a doctor's note is needed",
    },
];

pub struct Document {
    pub name: &'static str,
    pub date: &'static str,
    pub text: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub document: usize,
    pub topic: &'static str,
    /// In days or minutes where the document uses weeks or hours.
    pub value: f64,
    /// Who the rule is for; empty means everyone.
    pub group: String,
    pub quote: String,
}

const SYSTEM: &str = "You read one company document and copy out the rule for each topic, if the document has one. number: the figure \
as digits, exactly as written. only_for: the group or place the rule is limited to, in the document's words, or empty if it is for \
everyone. proof: the words of the document that contain the figure, copied character for character, at most one sentence. If the \
document says nothing about a topic, leave all three empty. A figure about something else does not count.";

fn schema() -> Value {
    let text = json!({"type": "string"});
    let rule = json!({
        "type": "object",
        "properties": {"number": text, "only_for": text, "proof": text},
        "required": ["number", "only_for", "proof"],
        "additionalProperties": false
    });
    let properties: serde_json::Map<String, Value> = TOPICS
        .iter()
        .map(|t| (t.id.to_string(), rule.clone()))
        .collect();
    let ids: Vec<&str> = TOPICS.iter().map(|t| t.id).collect();
    json!({"type": "object", "properties": properties, "required": ids, "additionalProperties": false})
}

const WORDS: [(&str, f64); 12] = [
    ("one", 1.0),
    ("two", 2.0),
    ("three", 3.0),
    ("four", 4.0),
    ("five", 5.0),
    ("six", 6.0),
    ("ten", 10.0),
    ("twelve", 12.0),
    ("first", 1.0),
    ("second", 2.0),
    ("third", 3.0),
    ("fourth", 4.0),
];

/// The rules of one document. Figures that are not in their proof, and proofs that are not in the
/// document, are dropped and counted.
pub fn read(llm: &dyn Llm, index: usize, d: &Document) -> Result<(Vec<Rule>, usize), Error> {
    let topics: String = TOPICS
        .iter()
        .map(|t| format!("{}: {}\n", t.id, t.about))
        .collect();
    let v = llm::ask_json(
        llm,
        SYSTEM,
        &format!("Topics:\n{topics}\nDocument \"{}\":\n{}", d.name, d.text),
        &schema(),
    )?;
    let (mut rules, mut dropped) = (Vec::new(), 0);
    for t in &TOPICS {
        let cell = |k: &str| v[t.id][k].as_str().unwrap_or_default().trim().to_string();
        let (number, quote, group) = (cell("number"), cell("proof"), cell("only_for"));
        if number.is_empty() {
            continue;
        }
        match figure(&number, &quote).filter(|_| contains_quote(d.text, &quote)) {
            Some(value) => {
                // A group the document does not name is an invention; "all employees" is no limit.
                let general = group.is_empty()
                    || !contains_quote(d.text, &group)
                    || EVERYONE.iter().any(|w| fold(&group).contains(w));
                rules.push(Rule {
                    document: index,
                    topic: t.id,
                    value,
                    group: if general { String::new() } else { group },
                    quote,
                });
            }
            None => dropped += 1,
        }
    }
    Ok((rules, dropped))
}

const EVERYONE: [&str; 5] = ["all ", "every", "employee", "staff", "colleague"];

/// The figure in days or minutes, if the quote really contains it.
fn figure(number: &str, quote: &str) -> Option<f64> {
    let said = words(quote);
    let word = |s: &str| WORDS.iter().find(|(w, _)| *w == s).map(|(_, n)| *n);
    let n = numbers_in(number)
        .first()
        .copied()
        .or_else(|| words(number).iter().find_map(|w| word(w)))?;
    let place = said
        .iter()
        .position(|w| word(w) == Some(n) || numbers_in(w).first() == Some(&n));
    let found = place.is_some() || numbers_in(quote).contains(&n);
    let unit = place
        .and_then(|p| said.get(p + 1))
        .map_or("", String::as_str);
    let factor = match unit {
        "week" | "weeks" => 7.0,
        "hour" | "hours" => 60.0,
        _ => 1.0,
    };
    found.then_some(n * factor)
}

#[derive(Debug, PartialEq)]
pub struct Conflict {
    pub topic: &'static str,
    pub rules: Vec<Rule>,
    /// Every differing rule names its own group, so both may be right.
    pub only_scope: bool,
}

/// Topics for which the documents do not give the same figure.
pub fn conflicts(rules: &[Rule]) -> Vec<Conflict> {
    TOPICS
        .iter()
        .filter_map(|t| {
            let mine: Vec<Rule> = rules.iter().filter(|r| r.topic == t.id).cloned().collect();
            let clash = |a: &Rule, b: &Rule| (a.value - b.value).abs() > 1e-9;
            let differ = mine.iter().any(|a| mine.iter().any(|b| clash(a, b)));
            let same_scope = mine.iter().any(|a| {
                mine.iter()
                    .any(|b| clash(a, b) && fold(&a.group) == fold(&b.group))
            });
            differ.then_some(Conflict {
                topic: t.id,
                rules: mine,
                only_scope: !same_scope,
            })
        })
        .collect()
}

/// Invented documents of one company, written at different times by different people.
pub const DOCUMENTS: [Document; 7] = [
    Document {
        name: "Travel policy",
        date: "2026-03-01",
        text: "Travel policy. Please book trains and flights through the travel desk. A hotel night may cost up to 160 euros, breakfast included. For meals we pay an allowance of 40 euros per day. Hand in your expenses within 30 days after the trip. Receipts are required from 25 euros. First class is not covered. If you miss a connection, call the travel desk; it is staffed until 20:00.",
    },
    Document {
        name: "Expense guide",
        date: "2024-06-15",
        text: "How to claim expenses. Open the app, take a photo, choose a project. You need a receipt for everything above 10 euros. Claims must reach accounting within two weeks of the purchase. Payment follows with the next salary, normally on the 28th. Hotels are reimbursed up to 160 euros a night. Purchases of 500 euros or more need the approval of your manager before you order.",
    },
    Document {
        name: "Employee handbook",
        date: "2025-01-10",
        text: "Welcome. Working time is 40 hours a week. You may work from home on two days a week. Holidays: you have 28 days a year; please ask for leave at least three weeks ahead. Up to five unused days move into the next year and must be taken by the end of March. If you are ill, tell your manager before 9:00. A doctor's note is needed from the third day of illness. The canteen is open from 11:30.",
    },
    Document {
        name: "Remote work policy",
        date: "2026-05-20",
        text: "Remote work. Everybody can work from home on up to three days a week, after the first month. Working from another country is possible for at most 20 days a year and only inside the EU. Tell HR four weeks before. The company pays 25 euros a month towards internet and power. Laptops must lock by themselves after 5 minutes.",
    },
    Document {
        name: "Information security rules",
        date: "2025-09-01",
        text: "Security rules. Passwords have at least 14 characters and are never reused. Use the password manager. The screen locks after 10 minutes without use. Lost devices are reported within one hour. Visitors wear a badge. Backups run every night and are kept for 35 days.",
    },
    Document {
        name: "New starter FAQ",
        date: "2023-11-02",
        text: "Questions new colleagues ask. How long must my password be? At least 8 characters. When do I get paid? On the 28th. How early do I request holiday? Three weeks before it starts. What if I am ill? Call in, and bring a doctor's note from the third day. Can I carry over holiday? Yes, five days. Where do I park? Behind building B, 60 spaces.",
    },
    Document {
        name: "Notes for the Lisbon office",
        date: "2026-02-11",
        text: "Lisbon office. These rules add to the general ones. In Lisbon, a hotel night may cost up to 130 euros. The meal allowance is 40 euros per day, as everywhere. Interns need the approval of their mentor for purchases from 100 euros. The office closes at 19:00 and has 14 desks for guests.",
    },
];

/// What a person finds in the documents: document, topic, figure in days or minutes.
pub const TRUTH: [(usize, &str, f64); 23] = [
    (0, "hotel", 160.0),
    (0, "meals", 40.0),
    (0, "claim_deadline", 30.0),
    (0, "receipt", 25.0),
    (1, "receipt", 10.0),
    (1, "claim_deadline", 14.0),
    (1, "hotel", 160.0),
    (1, "purchase", 500.0),
    (2, "remote", 2.0),
    (2, "leave_notice", 21.0),
    (2, "carry_over", 5.0),
    (2, "sick_note", 3.0),
    (3, "remote", 3.0),
    (3, "abroad", 20.0),
    (3, "lock", 5.0),
    (4, "password", 14.0),
    (4, "lock", 10.0),
    (5, "password", 8.0),
    (5, "leave_notice", 21.0),
    (5, "sick_note", 3.0),
    (5, "carry_over", 5.0),
    (6, "hotel", 130.0),
    (6, "meals", 40.0),
];

/// Topics where the documents contradict each other, and one where a place has its own rule.
pub const REAL: [&str; 5] = ["receipt", "claim_deadline", "remote", "lock", "password"];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn rule(document: usize, topic: &'static str, value: f64, group: &str) -> Rule {
        Rule {
            document,
            topic,
            value,
            group: group.into(),
            quote: String::new(),
        }
    }

    #[test]
    fn units_are_compared_not_words() {
        assert_eq!(figure("2", "within two weeks of the purchase"), Some(14.0));
        assert_eq!(figure("two", "within two weeks"), Some(14.0));
        assert_eq!(figure("30", "within 30 days"), Some(30.0));
        assert_eq!(figure("14", "within two weeks"), None);
        assert_eq!(figure("third", "from the third day"), Some(3.0));
        let same = [
            rule(0, "claim_deadline", 14.0, ""),
            rule(1, "claim_deadline", 14.0, ""),
        ];
        assert!(conflicts(&same).is_empty());
    }

    #[test]
    fn a_rule_for_one_place_is_not_a_contradiction() {
        let c = conflicts(&[
            rule(0, "hotel", 160.0, ""),
            rule(6, "hotel", 130.0, "In Lisbon"),
        ]);
        assert!(c[0].only_scope);
        let c = conflicts(&[
            rule(0, "hotel", 160.0, ""),
            rule(1, "hotel", 150.0, ""),
            rule(6, "hotel", 130.0, "In Lisbon"),
        ]);
        assert!(!c[0].only_scope);
    }

    #[test]
    fn figures_without_proof_are_dropped() {
        let empty = json!({"number": "", "only_for": "", "proof": ""});
        let mut v: serde_json::Map<String, Value> = TOPICS
            .iter()
            .map(|t| (t.id.to_string(), empty.clone()))
            .collect();
        v.insert("hotel".into(), json!({"number": "160", "only_for": "all employees", "proof": "A hotel night may cost up to 160 euros"}));
        v.insert(
            "meals".into(),
            json!({"number": "45", "only_for": "", "proof": "an allowance of 40 euros per day"}),
        );
        v.insert(
            "lock".into(),
            json!({"number": "5", "only_for": "", "proof": "The screen locks after 5 minutes"}),
        );
        let (rules, dropped) =
            read(&Scripted::new().json(Value::Object(v)), 0, &DOCUMENTS[0]).unwrap();
        assert_eq!((rules.len(), dropped), (1, 2));
        assert_eq!((rules[0].value, rules[0].group.as_str()), (160.0, ""));
    }

    #[test]
    fn the_expected_conflicts_follow_from_the_expected_figures() {
        let group = |d: usize| if d == 6 { "In Lisbon" } else { "" };
        let rules: Vec<Rule> = TRUTH
            .iter()
            .map(|(d, t, v)| {
                rule(
                    *d,
                    TOPICS.iter().find(|x| x.id == *t).unwrap().id,
                    *v,
                    group(*d),
                )
            })
            .collect();
        let mut found: Vec<&str> = conflicts(&rules)
            .iter()
            .filter(|c| !c.only_scope)
            .map(|c| c.topic)
            .collect();
        let mut real = REAL;
        found.sort_unstable();
        real.sort_unstable();
        assert_eq!(found, real);
    }
}
