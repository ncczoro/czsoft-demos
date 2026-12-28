//! "Tell #vip when an order above 500 euros is paid": plain words become an automation you can check.
//!
//! A language model fills in a form made of known events, conditions and actions. Code checks the form
//! against the catalogue and against the words of the request, tries it on sample events, sends mistakes
//! back once or twice, and says in plain words what the automation will do before anybody switches it on.

use czai::llm::{self, Error, Llm};
use czai::text::{fold, numbers_in, parse_number};
use serde_json::{Value, json};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Number,
    Text,
    YesNo,
}

pub struct EventType {
    pub name: &'static str,
    pub about: &'static str,
    pub fields: &'static [(&'static str, Kind)],
}

/// Everything that can start an automation.
pub const EVENTS: [EventType; 5] = [
    EventType {
        name: "order_paid",
        about: "an order is paid",
        fields: &[
            ("order", Kind::Number),
            ("customer", Kind::Text),
            ("email", Kind::Text),
            ("total", Kind::Number),
            ("country", Kind::Text),
            ("items", Kind::Number),
            ("first_order", Kind::YesNo),
        ],
    },
    EventType {
        name: "form_sent",
        about: "somebody sends the contact form",
        fields: &[
            ("name", Kind::Text),
            ("email", Kind::Text),
            ("topic", Kind::Text),
            ("message", Kind::Text),
        ],
    },
    EventType {
        name: "invoice_overdue",
        about: "an invoice is overdue",
        fields: &[
            ("invoice", Kind::Number),
            ("customer", Kind::Text),
            ("email", Kind::Text),
            ("total", Kind::Number),
            ("days_late", Kind::Number),
        ],
    },
    EventType {
        name: "stock_low",
        about: "a product runs low",
        fields: &[
            ("product", Kind::Text),
            ("left", Kind::Number),
            ("supplier", Kind::Text),
        ],
    },
    EventType {
        name: "review_posted",
        about: "a customer writes a review",
        fields: &[
            ("product", Kind::Text),
            ("stars", Kind::Number),
            ("text", Kind::Text),
            ("customer", Kind::Text),
            ("email", Kind::Text),
        ],
    },
];

pub const TEAM: [&str; 4] = ["Mia", "Omar", "Lena", "Jonas"];
const ACTIONS: [&str; 3] = ["email", "chat", "task"];
const COMPARING: [&str; 4] = ["above", "below", "at least", "at most"];
const OPS: [&str; 7] = [
    "is", "is not", "above", "below", "at least", "at most", "contains",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
    pub field: String,
    pub op: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub kind: String,
    pub to: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Workflow {
    pub event: String,
    pub conditions: Vec<Condition>,
    /// All conditions must hold, or one is enough.
    pub all: bool,
    pub actions: Vec<Action>,
}

#[derive(Clone, Debug)]
pub struct Event {
    pub name: &'static str,
    pub fields: Vec<(&'static str, String)>,
}

impl Event {
    pub fn get(&self, field: &str) -> &str {
        self.fields
            .iter()
            .find(|(f, _)| *f == field)
            .map_or("", |(_, v)| v)
    }

    pub fn number(&self, field: &str) -> f64 {
        self.get(field).parse().unwrap_or(f64::NAN)
    }
}

fn holds(c: &Condition, e: &Event) -> bool {
    let (have, want) = (e.get(&c.field), c.value.trim());
    if let (Ok(a), Some(b)) = (have.parse::<f64>(), amount(want)) {
        return match c.op.as_str() {
            "is" => a == b,
            "is not" => a != b,
            "above" => a > b,
            "below" => a < b,
            "at least" => a >= b,
            "at most" => a <= b,
            _ => false,
        };
    }
    let (have, want) = (fold(have), fold(want));
    match c.op.as_str() {
        "is" => have == want,
        "is not" => have != want,
        "contains" => have.contains(&want),
        _ => false,
    }
}

/// "1,000 euros" is 1000.
fn amount(s: &str) -> Option<f64> {
    let n = numbers_in(s);
    (n.len() == 1).then(|| n[0]).or_else(|| parse_number(s))
}

/// Puts the values of the event where the text says {field}.
fn fill(text: &str, e: &Event) -> String {
    e.fields.iter().fold(text.to_string(), |t, (f, v)| {
        t.replace(&format!("{{{f}}}"), v)
    })
}

/// What the automation does for one event.
pub fn run(w: &Workflow, e: &Event) -> Vec<Action> {
    let mut held = w.conditions.iter().map(|c| holds(c, e));
    let starts = e.name == w.event
        && (w.conditions.is_empty()
            || if w.all {
                held.all(|h| h)
            } else {
                held.any(|h| h)
            });
    if !starts {
        return vec![];
    }
    w.actions
        .iter()
        .map(|a| Action {
            kind: a.kind.clone(),
            to: fill(&a.to, e),
            text: fill(&a.text, e),
        })
        .collect()
}

/// Words that start with #, and e-mail addresses.
fn places(text: &str) -> Vec<String> {
    text.split(|c: char| c.is_whitespace() || ",;:()'\"".contains(c))
        .map(|w| w.trim_end_matches(['.', '!', '?']))
        .filter(|w| w.len() > 1 && (w.starts_with('#') || (w.contains('@') && w.contains('.'))))
        .map(str::to_lowercase)
        .collect()
}

fn quoted(text: &str) -> Vec<String> {
    text.replace(['\u{2018}', '\u{2019}'], "'")
        .split('\'')
        .skip(1)
        .step_by(2)
        .map(fold)
        .collect()
}

/// The comparison that the words around a number ask for: "30 days late or more" is "at least".
/// `None` if they name none that we know.
fn comparison(request: &str, n: f64) -> Option<&'static str> {
    let words: Vec<String> = request.split_whitespace().map(str::to_lowercase).collect();
    let ends = |w: &str| w.ends_with([',', '.', ':', ';', '?', '!']);
    let bare = |w: &String| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    let i = words.iter().position(|w| amount(&bare(w)) == Some(n))?;
    let before: Vec<String> = words[..i]
        .iter()
        .rev()
        .take(3)
        .take_while(|w| !ends(w))
        .map(bare)
        .collect();
    let before = format!(
        " {} ",
        before.into_iter().rev().collect::<Vec<_>>().join(" ")
    );
    let mut after = String::from(" ");
    for (k, w) in words[i..].iter().take(6).enumerate() {
        if k > 0 {
            after += &bare(w);
            after.push(' ');
        }
        if ends(w) {
            break;
        }
    }
    let has = |t: &str, list: &[&str]| list.iter().any(|p| t.contains(&format!(" {p} ")));
    // "No more than" before "more than".
    if has(
        &before,
        &[
            "at most",
            "up to",
            "no more than",
            "not more than",
            "maximum",
        ],
    ) || has(&after, &["or less", "or fewer", "or below", "or under"])
    {
        Some("at most")
    } else if has(
        &before,
        &["at least", "no less than", "no fewer than", "minimum"],
    ) || has(
        &after,
        &["or more", "or above", "or over", "and more", "and up"],
    ) {
        Some("at least")
    } else if has(
        &before,
        &["more than", "over", "above", "exceeds", "exceeding"],
    ) {
        Some("above")
    } else if has(&before, &["less than", "fewer than", "below", "under"]) {
        Some("below")
    } else {
        None
    }
}

/// What the words of the request already say is not left to the model: the comparison next to a number,
/// and the kind of action, which follows from the receiver.
fn settle(w: &mut Workflow, request: &str) {
    let event = EVENTS.iter().find(|e| e.name == w.event);
    for c in &mut w.conditions {
        let text = event.is_some_and(|e| e.fields.contains(&(c.field.as_str(), Kind::Text)));
        if let Some(op) = amount(&c.value).and_then(|n| comparison(request, n)) {
            c.op = op.into();
        } else if text && COMPARING.contains(&c.op.as_str()) && !negated(request) {
            // Nothing is above "Norway".
            c.op = "contains".into();
        }
    }
    for a in &mut w.actions {
        if a.to.starts_with('#') {
            a.kind = "chat".into();
        } else if a.to.contains('@') || a.to == "{email}" {
            a.kind = "email".into();
        } else if TEAM.contains(&a.to.as_str()) {
            a.kind = "task".into();
        }
    }
}

fn starts(w: &Workflow, trial: &[Event]) -> bool {
    trial.iter().any(|e| !run(w, e).is_empty())
}

/// An automation that never starts is often one step from the right one: a limit at the edge of what happens
/// ("above 5 stars"), or a word looked for in the wrong field. Takes that step if there is exactly one.
fn repair(w: &Workflow, request: &str, trial: &[Event]) -> Option<Workflow> {
    let event = EVENTS.iter().find(|e| e.name == w.event)?;
    let mut found = Vec::new();
    for (i, c) in w.conditions.iter().enumerate() {
        let steps: Vec<Condition> = match amount(&c.value) {
            Some(n) if comparison(request, n).is_none() => vec![Condition {
                op: "is".into(),
                ..c.clone()
            }],
            Some(_) => vec![],
            None => event
                .fields
                .iter()
                .filter(|(f, k)| *k == Kind::Text && *f != c.field)
                .map(|(f, _)| Condition {
                    field: f.to_string(),
                    op: "contains".into(),
                    value: c.value.clone(),
                })
                .collect(),
        };
        for s in steps {
            let mut x = w.clone();
            x.conditions[i] = s;
            if starts(&x, trial) && problems(&x, request).is_empty() {
                found.push(x);
            }
        }
    }
    (found.len() == 1).then(|| found.remove(0))
}

/// Why an automation would not have started: the values its fields really had, and where a word does stand.
fn hint(w: &Workflow, trial: &[Event]) -> String {
    let same: Vec<&Event> = trial.iter().filter(|e| e.name == w.event).collect();
    let mut out = Vec::new();
    for c in &w.conditions {
        let numbers: Vec<f64> = same
            .iter()
            .filter_map(|e| e.get(&c.field).parse().ok())
            .collect();
        if let (Some(low), Some(high)) = (
            numbers.iter().copied().reduce(f64::min),
            numbers.iter().copied().reduce(f64::max),
        ) {
            out.push(format!("{} was between {low} and {high}", c.field));
            continue;
        }
        let mut values: Vec<&str> = same.iter().map(|e| e.get(&c.field)).collect();
        values.sort_unstable();
        values.dedup();
        values.truncate(6);
        out.push(format!("{} was {}", c.field, values.join(", ")));
        let word = fold(&c.value);
        let mut places: Vec<&str> = same
            .iter()
            .flat_map(|e| &e.fields)
            .filter(|(f, v)| *f != c.field && fold(v).contains(&word))
            .map(|(f, _)| *f)
            .collect();
        places.sort_unstable();
        places.dedup();
        for p in places {
            out.push(format!("\"{}\" stands in {p}", c.value));
        }
    }
    out.join("; ")
}

/// "Not", "except" and "unless" turn a condition round.
fn negated(request: &str) -> bool {
    let t = request.to_lowercase().replace('\u{2019}', "'");
    t.contains("n't")
        || t.split(|c: char| !c.is_alphanumeric())
            .any(|w| ["not", "except", "unless"].contains(&w))
}

/// Everything that keeps an automation from being switched on.
pub fn problems(w: &Workflow, request: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Some(event) = EVENTS.iter().find(|e| e.name == w.event) else {
        return vec![format!("there is no event {}", w.event)];
    };
    let known = |f: &str| event.fields.iter().find(|(n, _)| *n == f).map(|(_, k)| *k);
    let names = event
        .fields
        .iter()
        .map(|f| f.0)
        .collect::<Vec<_>>()
        .join(", ");
    let said = numbers_in(request);
    for c in &w.conditions {
        let Some(kind) = known(&c.field) else {
            out.push(format!(
                "{} has no field {}; it has {names}",
                w.event, c.field
            ));
            continue;
        };
        let comparing = COMPARING.contains(&c.op.as_str());
        match kind {
            Kind::Number => match amount(&c.value) {
                None => out.push(format!("{} must be compared with a number, not \"{}\"", c.field, c.value)),
                Some(_) if c.op == "contains" => out.push(format!("{} is a number and cannot contain something", c.field)),
                // A limit nobody named is invented, or the wrong comparison was chosen.
                Some(n) if !said.contains(&n) => out.push(format!("the number {n} is not in the request; use a number as it stands there, or field \"none\" if the request sets no limit")),
                Some(_) => {}
            },
            Kind::Text if comparing => out.push(format!("{} is a text and cannot be {} something; use \"is\" or \"contains\"", c.field, c.op)),
            Kind::YesNo if !["yes", "no"].contains(&c.value.to_lowercase().as_str()) => out.push(format!("{} is yes or no", c.field)),
            _ if c.value.trim().is_empty() => out.push(format!("the value for {} is missing", c.field)),
            _ => {}
        }
    }
    if w.actions.is_empty() {
        out.push("there is no action".into());
    }
    for a in &w.actions {
        let ok = match a.kind.as_str() {
            "email" => {
                (a.to.contains('@') && a.to.contains('.'))
                    || (a.to == "{email}" && known("email").is_some())
            }
            "chat" => a.to.starts_with('#') && a.to.len() > 1,
            _ => TEAM.contains(&a.to.as_str()),
        };
        if !ok {
            out.push(match a.kind.as_str() {
                "email" => format!(
                    "\"{}\" is not an e-mail address; for the person in the event write {{email}}",
                    a.to
                ),
                "chat" => format!("\"{}\" is not a channel; channels start with #", a.to),
                _ => format!("\"{}\" is not in the team ({})", a.to, TEAM.join(", ")),
            });
        }
        // "#vip: #vip" tells nobody anything.
        let words = a
            .text
            .split_whitespace()
            .filter(|w| w.chars().any(char::is_alphanumeric) && !fold(&a.to).contains(&fold(w)))
            .count();
        if words < 2 {
            out.push(format!(
                "the text for {} says nothing; say what happened or what to do, with {{field}} for the values",
                a.to
            ));
        }
        for part in a.text.split('{').skip(1) {
            let name = part.split('}').next().unwrap_or_default();
            if known(name).is_none() {
                out.push(format!(
                    "{} has no field {{{name}}}; it has {names}",
                    w.event
                ));
            }
        }
    }
    // What the request names must be used, and nothing else may be.
    let (wanted, used) = (
        places(request),
        w.actions
            .iter()
            .map(|a| a.to.to_lowercase())
            .collect::<Vec<_>>(),
    );
    for p in wanted.iter().filter(|p| !used.contains(p)) {
        out.push(format!("nothing is sent to {p}"));
    }
    for u in used
        .iter()
        .filter(|u| (u.starts_with('#') || u.contains('@')) && !wanted.contains(u))
    {
        out.push(format!("{u} is not in the request"));
    }
    // "lena@fjord.example" is an address and not a task for Lena.
    let words = fold(
        &request
            .split_whitespace()
            .filter(|w| !w.contains('@'))
            .collect::<Vec<_>>()
            .join(" "),
    );
    for t in TEAM {
        let named = words
            .split(|c: char| !c.is_alphanumeric())
            .any(|x| x == fold(t));
        let has = w.actions.iter().any(|a| a.kind == "task" && a.to == t);
        if named && !has {
            out.push(format!("there is no task for {t}"));
        }
        if has && !named {
            out.push(format!("{t} is not in the request"));
        }
    }
    // A limit that is lost would start the automation far too often.
    for n in &said {
        if !w.conditions.iter().any(|c| amount(&c.value) == Some(*n)) {
            out.push(format!("no condition uses the number {n}"));
        }
    }
    for q in quoted(request) {
        if !w.conditions.iter().any(|c| fold(&c.value).contains(&q)) {
            out.push(format!("no condition uses '{q}'"));
        }
    }
    if negated(request)
        && !w
            .conditions
            .iter()
            .any(|c| c.op == "is not" || c.value.eq_ignore_ascii_case("no"))
    {
        out.push("the request says \"not\"; no condition says \"is not\"".into());
    }
    out
}

impl fmt::Display for Workflow {
    /// Written by code from the checked form, so it says what will happen and not what the model meant.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let about = EVENTS
            .iter()
            .find(|e| e.name == self.event)
            .map_or(self.event.as_str(), |e| e.about);
        write!(f, "When {about}")?;
        let list: Vec<String> = self
            .conditions
            .iter()
            .map(|c| match c.op.as_str() {
                "contains" => format!("{} contains \"{}\"", c.field, c.value),
                "is" | "is not" => format!("{} {} {}", c.field, c.op, c.value),
                op => format!("{} is {op} {}", c.field, c.value),
            })
            .collect();
        if !list.is_empty() {
            write!(
                f,
                " and {}",
                list.join(if self.all { " and " } else { " or " })
            )?;
        }
        for (i, a) in self.actions.iter().enumerate() {
            let what = match a.kind.as_str() {
                "email" => "send an e-mail to",
                "chat" => "write in",
                _ => "create a task for",
            };
            write!(f, "\n  {}. {what} {}: {}", i + 1, a.to, a.text)?;
        }
        Ok(())
    }
}

const SYSTEM: &str = "You turn a request into an automation by filling in a form. You use only the events, fields and actions of the catalogue. You add nothing that was not asked for.";

fn schema() -> Value {
    let mut fields: Vec<&str> = EVENTS
        .iter()
        .flat_map(|e| e.fields.iter().map(|f| f.0))
        .collect();
    fields.sort_unstable();
    fields.dedup();
    fields.push("none");
    let condition = json!({
        "type": "object",
        "properties": {
            "field": {"type": "string", "enum": fields},
            "is": {"type": "string", "enum": OPS},
            "value": {"type": "string", "maxLength": 60},
        },
        "required": ["field", "is", "value"],
        "additionalProperties": false,
    });
    let mut kinds = ACTIONS.to_vec();
    kinds.push("none");
    let action = json!({
        "type": "object",
        "properties": {
            "a_do": {"type": "string", "enum": kinds},
            "b_to": {"type": "string", "maxLength": 60},
            "c_text": {"type": "string", "maxLength": 200},
        },
        "required": ["a_do", "b_to", "c_text"],
        "additionalProperties": false,
    });
    json!({
        "type": "object",
        "properties": {
            "a_event": {"type": "string", "enum": EVENTS.map(|e| e.name)},
            "b_condition_1": condition,
            "b_condition_2": condition,
            "b_join": {"type": "string", "enum": ["and", "or"]},
            "c_action_1": action,
            "c_action_2": action,
        },
        "required": ["a_event", "b_condition_1", "b_condition_2", "b_join", "c_action_1", "c_action_2"],
        "additionalProperties": false,
    })
}

fn from_form(v: &Value) -> Workflow {
    let s = |v: &Value| v.as_str().unwrap_or_default().trim().to_string();
    Workflow {
        event: s(&v["a_event"]),
        conditions: ["b_condition_1", "b_condition_2"]
            .iter()
            .map(|k| &v[*k])
            .filter(|c| c["field"] != "none")
            .map(|c| Condition {
                field: s(&c["field"]),
                op: s(&c["is"]),
                value: s(&c["value"]).trim_matches(['\'', '"']).into(),
            })
            .collect(),
        all: v["b_join"] != "or",
        actions: ["c_action_1", "c_action_2"]
            .iter()
            .map(|k| &v[*k])
            .filter(|a| a["a_do"] != "none")
            .map(|a| Action {
                kind: s(&a["a_do"]),
                to: s(&a["b_to"]),
                text: s(&a["c_text"]),
            })
            .collect(),
    }
}

fn prompt(request: &str) -> String {
    let kind = |k: Kind| match k {
        Kind::Number => "number",
        Kind::Text => "text",
        Kind::YesNo => "yes or no",
    };
    let events: String = EVENTS
        .iter()
        .map(|e| {
            format!(
                "- {}: {}. Fields: {}\n",
                e.name,
                e.about,
                e.fields
                    .iter()
                    .map(|(n, k)| format!("{n} ({})", kind(*k)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect();
    format!(
        "Events:\n{events}\nActions:\n- email: to is an address, or {{email}} for the person in the event\n- chat: to is a channel such as #sales\n- task: to is one person of the team: {}\n\n\
         Request: {request}\n\n\
         a_event: the event that starts it.\n\
         b_condition_1, b_condition_2: only what the request demands, otherwise field \"none\". \"More than\" is \"above\", \"or more\" is \"at least\", \"or less\" is \"at most\".\n\
         b_join: \"or\" if one condition is enough.\n\
         c_action_1, c_action_2: what to do, for whom, and the text they get, otherwise \"none\". In the text, {{field}} is replaced by the value from the event.",
        TEAM.join(", ")
    )
}

fn ask(llm: &dyn Llm, user: &str) -> Result<Option<Workflow>, Error> {
    match llm::ask_json(llm, SYSTEM, user, &schema()) {
        Ok(v) => Ok(Some(from_form(&v))),
        Err(Error::Invalid(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

/// The first answer, used as it is.
pub fn in_one_go(llm: &dyn Llm, request: &str) -> Result<Option<Workflow>, Error> {
    ask(llm, &prompt(request))
}

pub struct Built {
    /// `None`: a person has to build it.
    pub workflow: Option<Workflow>,
    /// What the checks said about each try that failed.
    pub mistakes: Vec<Vec<String>>,
}

/// `trial`: events to try the automation on. One that none of them would have started is most likely wrong.
pub fn build(llm: &dyn Llm, request: &str, trial: &[Event]) -> Result<Built, Error> {
    let first = prompt(request);
    let mut user = first.clone();
    let mut mistakes = Vec::new();
    for _ in 0..3 {
        let Some(mut w) = ask(llm, &user)? else {
            mistakes.push(vec!["the answer could not be read".into()]);
            continue;
        };
        settle(&mut w, request);
        let mut wrong = problems(&w, request);
        if wrong.is_empty() && !trial.is_empty() && !starts(&w, trial) {
            let better = repair(&w, request, trial);
            wrong.push(format!(
                "it would have started for none of the last {} events: {}",
                trial.len(),
                hint(&w, trial)
            ));
            if better.is_some() {
                mistakes.push(wrong);
                return Ok(Built {
                    workflow: better,
                    mistakes,
                });
            }
        }
        if wrong.is_empty() {
            return Ok(Built {
                workflow: Some(w),
                mistakes,
            });
        }
        user = format!(
            "{first}\n\nYour last answer was:\n{w}\nIt cannot be used:\n- {}",
            wrong.join("\n- ")
        );
        mistakes.push(wrong);
    }
    Ok(Built {
        workflow: None,
        mistakes,
    })
}

pub mod samples;

#[cfg(test)]
mod tests {
    use super::samples::*;
    use super::*;
    use czai::llm::Scripted;

    fn form(event: &str, condition: [&str; 3], actions: [[&str; 3]; 2]) -> Value {
        let none = json!({"field": "none", "is": "is", "value": ""});
        let a = |[k, to, text]: [&str; 3]| json!({"a_do": k, "b_to": to, "c_text": text});
        json!({"a_event": event, "b_condition_1": {"field": condition[0], "is": condition[1], "value": condition[2]}, "b_condition_2": none, "b_join": "and", "c_action_1": a(actions[0]), "c_action_2": a(actions[1])})
    }

    const VIP: &str = "When an order above 500 euros is paid, tell #vip and give Mia a task.";

    fn good() -> Value {
        form(
            "order_paid",
            ["total", "above", "500 euros"],
            [
                ["chat", "#vip", "Order {order}: {total}"],
                ["task", "Mia", "Call {customer}"],
            ],
        )
    }

    #[test]
    fn a_checked_automation_does_what_was_asked_on_every_event() {
        let b = build(&Scripted::new().json(good()), VIP, &events()).unwrap();
        let w = b.workflow.unwrap();
        for e in events() {
            let expected = if e.name == "order_paid" && e.number("total") > 500.0 {
                2
            } else {
                0
            };
            assert_eq!(run(&w, &e).len(), expected);
        }
        let e = events()
            .into_iter()
            .find(|e| !run(&w, e).is_empty())
            .unwrap();
        assert!(!run(&w, &e)[0].text.contains('{'));
        assert_eq!(
            w.to_string(),
            "When an order is paid and total is above 500 euros\n  1. write in #vip: Order {order}: {total}\n  2. create a task for Mia: Call {customer}"
        );
    }

    #[test]
    fn mistakes_go_back_to_the_model() {
        let bad = form(
            "order_paid",
            ["stars", "above", "500"],
            [["chat", "#vip", "Order {number}"], ["none", "", ""]],
        );
        let llm = Scripted::new().json(bad).json(good());
        let b = build(&llm, VIP, &events()).unwrap();
        assert!(b.workflow.is_some());
        let said = b.mistakes[0].join("\n");
        assert!(
            said.contains("no field stars")
                && said.contains("no field {number}")
                && said.contains("no task for Mia"),
            "{said}"
        );
        assert!(llm.requests()[1].user_text().contains("no task for Mia"));
    }

    #[test]
    fn nothing_invented_gets_through() {
        let w = |v: Value| problems(&from_form(&v), VIP);
        assert!(w(good()).is_empty());
        let changed = |a: [&str; 3], c: [&str; 3]| {
            w(form(
                "order_paid",
                c,
                [["chat", "#vip", "Call the customer"], a],
            ))
        };
        let limit = ["total", "above", "500"];
        assert!(
            changed(
                ["task", "Mia", "Call the customer"],
                ["total", "at least", "501"]
            )[0]
            .contains("501 is not in the request")
        );
        assert!(
            changed(["task", "Eve", "Call the customer"], limit)[0].contains("not in the team")
        );
        assert!(
            changed(["task", "Omar", "Call the customer"], limit)
                .iter()
                .any(|p| p.contains("Omar is not in the request"))
        );
        assert!(
            changed(["email", "boss@other.example", "Call the customer"], limit)
                .iter()
                .any(|p| p.contains("boss@other.example is not in the request"))
        );
    }

    #[test]
    fn after_three_tries_a_person_builds_it() {
        let bad = form(
            "stock_low",
            ["total", "above", "500"],
            [["none", "", ""], ["none", "", ""]],
        );
        let llm = Scripted::new()
            .json(bad.clone())
            .json(bad.clone())
            .json(bad);
        let b = build(&llm, VIP, &events()).unwrap();
        assert!(b.workflow.is_none() && b.mistakes.len() == 3);
    }

    #[test]
    fn the_words_around_a_number_name_the_comparison() {
        for (text, n, want) in [
            (
                "a review with 2 stars or less comes in",
                2.0,
                Some("at most"),
            ),
            (
                "invoices that are 30 days late or more.",
                30.0,
                Some("at least"),
            ),
            (
                "Orders worth at least 1,000 euros need papers",
                1000.0,
                Some("at least"),
            ),
            ("no more than 5 pieces", 5.0, Some("at most")),
            (
                "more than 14 days late, send a mail or more",
                14.0,
                Some("above"),
            ),
            ("an order below 10 euros is paid", 10.0, Some("below")),
            ("who gives us 5 stars", 5.0, None),
        ] {
            assert_eq!(comparison(text, n), want, "{text}");
        }
    }

    #[test]
    fn a_wrong_comparison_a_lost_not_and_an_empty_text_come_back() {
        let ask = |request: &str, v: Value| problems(&from_form(&v), request).join("\n");
        let none = ["none", "", ""];
        let told = ["chat", "#shop", "Order {order} is paid"];
        let v = form("order_paid", ["total", "above", "10"], [told, none]);
        let mut w = from_form(&v);
        settle(&mut w, "Orders of 10 euros or more: #shop");
        assert_eq!(w.conditions[0].op, "at least");
        assert_eq!(ask("Orders above 10 euros: #shop", v), "");
        let v = form("order_paid", ["country", "is", "Norway"], [told, none]);
        assert!(ask("Orders not from Norway: #shop", v).contains("is not"));
        let v = form(
            "order_paid",
            ["none", "is", ""],
            [["chat", "#shop", "#shop"], none],
        );
        assert!(ask("Every order: #shop", v).contains("says nothing"));
        // The address holds the name of a colleague, and still nobody asked for a task.
        let mail = ["email", "lena@fjord.example", "{name} asks about {topic}"];
        let v = form("form_sent", ["none", "is", ""], [mail, none]);
        assert_eq!(ask("Every form goes to lena@fjord.example.", v), "");
    }

    #[test]
    fn a_limit_cannot_get_lost() {
        let v = form(
            "order_paid",
            ["none", "is", ""],
            [
                ["chat", "#vip", "Order {order} is paid"],
                ["task", "Mia", "Call {customer}"],
            ],
        );
        assert_eq!(
            problems(&from_form(&v), VIP),
            ["no condition uses the number 500"]
        );
    }

    #[test]
    fn the_receiver_names_the_kind_of_action() {
        let v = form(
            "order_paid",
            ["none", "is", ""],
            [["email", "#shop", "x"], ["chat", "Mia", "x"]],
        );
        let mut w = from_form(&v);
        settle(&mut w, "");
        assert_eq!(
            [w.actions[0].kind.as_str(), &w.actions[1].kind],
            ["chat", "task"]
        );
    }

    #[test]
    fn a_word_in_another_field_is_pointed_out() {
        let v = form(
            "form_sent",
            ["topic", "contains", "refund"],
            [["chat", "#shop", "A refund"], ["none", "", ""]],
        );
        let told = hint(&from_form(&v), &events());
        assert!(
            told.contains("topic was delivery, partnership, press, repair"),
            "{told}"
        );
        assert!(told.contains("\"refund\" stands in message"), "{told}");
    }

    #[test]
    fn code_takes_the_one_step_that_is_missing() {
        let mail = [
            ["email", "{email}", "Thank you, {customer}"],
            ["none", "", ""],
        ];
        let v = form("review_posted", ["stars", "above", "5"], mail);
        let b = build(
            &Scripted::new().json(v),
            "Thank everyone by e-mail who gives us 5 stars.",
            &events(),
        )
        .unwrap();
        assert!(b.mistakes[0][0].contains("stars was between 1 and 5"));
        assert_eq!(b.workflow.unwrap().conditions[0].op, "is");
        let chat = [["chat", "#shop", "{name} wants a refund"], ["none", "", ""]];
        let v = form("form_sent", ["topic", "contains", "refund"], chat);
        let b = build(
            &Scripted::new().json(v),
            "Forms with 'refund': tell #shop.",
            &events(),
        )
        .unwrap();
        assert_eq!(b.workflow.unwrap().conditions[0].field, "message");
    }

    #[test]
    fn what_never_starts_is_sent_back() {
        let v = |n: &str| {
            form(
                "order_paid",
                ["total", "above", n],
                [["chat", "#vip", "Order {order} is paid"], ["none", "", ""]],
            )
        };
        let llm = Scripted::new()
            .json(v("5000"))
            .json(v("5000"))
            .json(v("5000"));
        let b = build(&llm, "Orders above 5000 euros: #vip", &events()).unwrap();
        assert!(
            b.workflow.is_none() && b.mistakes[2][0].contains("total was between 9.5 and 1500")
        );
    }

    #[test]
    fn every_request_has_events_that_start_it_and_events_that_do_not() {
        let all = events();
        for t in REQUESTS.iter().chain(&UNSEEN) {
            let n = all.iter().filter(|e| (t.when)(e)).count();
            assert!(n > 0 && n < all.len(), "{}", t.text);
        }
    }
}
