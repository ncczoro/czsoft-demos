//! A memory for an assistant: what is true now, what was true in March, and where it comes from.
//!
//! Many memories store sentences and hope that search finds the newest. Here a language model only copies
//! facts out of a message; code keeps them with a date, closes the old one when a new one arrives, and
//! answers from that table. What nobody has said is "not known", and what must be forgotten is gone.

use czai::date::Date;
use czai::llm::{self, Error, Llm};
use czai::text::{contains_quote, fold};
use serde_json::{Map, Value, json};

/// What is worth remembering about a customer. `many`: several can be true at once.
pub struct Topic {
    pub id: &'static str,
    pub about: &'static str,
    pub many: bool,
}

const fn t(id: &'static str, about: &'static str, many: bool) -> Topic {
    Topic { id, about, many }
}

pub const TOPICS: [Topic; 7] = [
    t("address", "street and town to deliver to", false),
    t(
        "allergy",
        "food that must not be served because somebody cannot eat it",
        true,
    ),
    t("budget", "money for each meal or each month", false),
    t("contact", "name of the person to talk to", false),
    t("day", "weekday of the delivery", false),
    t("guests", "how many people eat", false),
    t("phone", "telephone number", false),
];

pub fn topic(id: &str) -> Option<&'static Topic> {
    TOPICS.iter().find(|t| t.id == id)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    pub topic: &'static str,
    pub value: String,
    pub from: Date,
    pub until: Option<Date>,
    /// Number of the message it comes from.
    pub source: usize,
}

#[derive(Default)]
pub struct Memory {
    pub facts: Vec<Fact>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Known(Vec<Fact>),
    /// Something was said about it, but not for that day.
    NotThen,
    NotKnown,
}

impl Memory {
    pub fn learn(&mut self, topic: &'static Topic, value: &str, on: Date, source: usize) {
        let open = |f: &&mut Fact| f.topic == topic.id && f.until.is_none();
        let same = |f: &Fact| fold(&f.value) == fold(value);
        if self.facts.iter_mut().filter(open).any(|f| same(f)) {
            return;
        }
        if !topic.many {
            for f in self.facts.iter_mut().filter(open) {
                f.until = Some(on);
            }
        }
        self.facts.push(Fact {
            topic: topic.id,
            value: value.into(),
            from: on,
            until: None,
            source,
        });
    }

    /// No longer true from this day on; the past stays as it was.
    pub fn end(&mut self, topic: &str, value: &str, on: Date) {
        for f in self
            .facts
            .iter_mut()
            .filter(|f| f.topic == topic && f.until.is_none() && fold(&f.value) == fold(value))
        {
            f.until = Some(on);
        }
    }

    /// Gone for good, past included. Returns how many facts were deleted.
    pub fn forget(&mut self, topic: &str) -> usize {
        let before = self.facts.len();
        self.facts.retain(|f| f.topic != topic);
        before - self.facts.len()
    }

    pub fn ask(&self, topic: &str, on: Date) -> Answer {
        let all: Vec<&Fact> = self.facts.iter().filter(|f| f.topic == topic).collect();
        let then: Vec<Fact> = all
            .iter()
            .filter(|f| f.from <= on && f.until.is_none_or(|u| on < u))
            .map(|f| (*f).clone())
            .collect();
        match (all.is_empty(), then.is_empty()) {
            (true, _) => Answer::NotKnown,
            (_, true) => Answer::NotThen,
            _ => Answer::Known(then),
        }
    }
}

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// The day a question is about: "in March", "on 3 May", "on 2026-04-02". Otherwise today.
pub fn day_in(question: &str, today: Date) -> Date {
    let text = fold(question);
    let tokens: Vec<&str> = text
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|w| !w.is_empty())
        .collect();
    if let Some(d) = tokens.iter().find_map(|w| Date::parse(w)) {
        return d;
    }
    for (i, w) in tokens.iter().enumerate() {
        let Some(m) = MONTHS.iter().position(|m| m == w) else {
            continue;
        };
        let month = m as u32 + 1;
        // "may" is mostly a verb.
        if *w == "may"
            && !(i > 0
                && (["in", "of", "since", "until"].contains(&tokens[i - 1])
                    || tokens[i - 1].parse::<u32>().is_ok()))
        {
            continue;
        }
        let day = [i.checked_sub(1), Some(i + 1)]
            .into_iter()
            .flatten()
            .filter_map(|j| tokens.get(j)?.parse::<u32>().ok())
            .find(|d| (1..=31).contains(d));
        // Always the last one gone by; a month without a day means its middle.
        let year = if month > today.month {
            today.year - 1
        } else {
            today.year
        };
        if let Some(d) = Date::new(year, month, day.unwrap_or(15)) {
            return d.min(today);
        }
    }
    today
}

const SYSTEM: &str = "You read messages from a customer of a kitchen that delivers lunch to offices. You copy facts, word for word, and add nothing.";

/// Copies the lasting facts of one message into the memory. Returns what was learned or ended.
pub fn read(
    llm: &dyn Llm,
    memory: &mut Memory,
    text: &str,
    on: Date,
    source: usize,
) -> Result<Vec<String>, Error> {
    let mut fields = Map::new();
    for t in &TOPICS {
        fields.insert(t.id.into(), json!({"type": "string", "maxLength": 60}));
    }
    let schema = json!({
        "type": "object",
        "properties": fields,
        "required": TOPICS.iter().map(|t| t.id).collect::<Vec<_>>(),
        "additionalProperties": false,
    });
    let list: String = TOPICS
        .iter()
        .map(|t| format!("- {}: {}\n", t.id, t.about))
        .collect();
    let user = format!(
        "Message:\n\"{text}\"\n\nCopy what the message says about the customer from now on. Leave everything else empty (\"\"). \
         Only this one time, questions, and things that are no longer true: empty as well.\n{list}"
    );
    let v: Value = match llm::ask_json(llm, SYSTEM, &user, &schema) {
        Ok(v) => v,
        Err(Error::Invalid(_)) => return Ok(vec![]),
        Err(e) => return Err(e),
    };
    let mut done = Vec::new();
    // First what has ended, so that a new value is not closed at once.
    let open: Vec<Fact> = memory
        .facts
        .iter()
        .filter(|f| f.until.is_none())
        .cloned()
        .collect();
    for f in open {
        let t = topic(f.topic).expect("a known topic");
        // Only values that stand in the message again can have been taken back.
        if t.many && contains_quote(text, &f.value) && ended(llm, text, &f)? {
            memory.end(f.topic, &f.value, on);
            done.push(format!("{} {} ended", f.topic, f.value));
        }
    }
    for t in &TOPICS {
        let value = v[t.id]
            .as_str()
            .unwrap_or_default()
            .trim()
            .trim_end_matches('.');
        let ended_now = done.iter().any(|d| *d == format!("{} {value} ended", t.id));
        if value.is_empty() || ended_now || !contains_quote(text, value) || !plausible(t.id, value)
        {
            continue;
        }
        let before = memory.facts.len();
        for part in if t.many {
            value.split(" and ").flat_map(|p| p.split(", ")).collect()
        } else {
            vec![value]
        } {
            memory.learn(t, part.trim(), on, source);
        }
        if memory.facts.len() > before {
            done.push(format!("{} = {value}", t.id));
        }
    }
    Ok(done)
}

/// What a value must look like.
fn plausible(topic: &str, value: &str) -> bool {
    let digits = value.chars().filter(char::is_ascii_digit).count();
    let low = fold(value);
    match topic {
        "phone" => digits >= 7,
        "guests" => (1..=4).contains(&digits),
        "budget" => digits >= 1,
        "day" => ["monday", "tuesday", "wednesday", "thursday", "friday"]
            .iter()
            .any(|d| low.contains(d)),
        "address" => digits >= 1 && value.split_whitespace().count() >= 2,
        "contact" => value.starts_with(char::is_uppercase) && digits == 0,
        _ => digits == 0,
    }
}

fn ended(llm: &dyn Llm, text: &str, f: &Fact) -> Result<bool, Error> {
    let schema = json!({
        "type": "object",
        "properties": {
            "because": {"type": "string", "maxLength": 120},
            "yes": {"type": "boolean"},
        },
        "required": ["because", "yes"],
        "additionalProperties": false,
    });
    let user = format!(
        "Message:\n\"{text}\"\n\nSo far we have noted: {}: {}. Does the message say that this is over and no longer true?",
        f.topic, f.value
    );
    match llm::ask_json(llm, SYSTEM, &user, &schema) {
        Ok(v) => Ok(v["yes"] == true),
        Err(Error::Invalid(_)) => Ok(false),
        Err(e) => Err(e),
    }
}

/// Which topic a question is about. The answer itself comes from the table.
pub fn topic_of(llm: &dyn Llm, question: &str) -> Result<Option<&'static Topic>, Error> {
    let mut ids: Vec<&str> = TOPICS.iter().map(|t| t.id).collect();
    ids.push("none");
    let schema = json!({
        "type": "object",
        "properties": {
            "because": {"type": "string", "maxLength": 100},
            "topic": {"type": "string", "enum": ids},
        },
        "required": ["because", "topic"],
        "additionalProperties": false,
    });
    let list: String = TOPICS
        .iter()
        .map(|t| format!("- {}: {}\n", t.id, t.about))
        .collect();
    match llm::ask_json(
        llm,
        "You sort questions about a customer.",
        &format!(
            "Question: {question}\n\nWhich of these does it ask for?\n{list}- none: something else"
        ),
        &schema,
    ) {
        Ok(v) => Ok(topic(v["topic"].as_str().unwrap_or_default())),
        Err(Error::Invalid(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn answer(
    llm: &dyn Llm,
    memory: &Memory,
    question: &str,
    today: Date,
) -> Result<Answer, Error> {
    Ok(match topic_of(llm, question)? {
        Some(t) => memory.ask(t.id, day_in(question, today)),
        None => Answer::NotKnown,
    })
}

/// The two usual ways: the last messages, or all of them, in front of the model.
pub fn from_messages(
    llm: &dyn Llm,
    messages: &[(Date, &str)],
    question: &str,
    today: Date,
) -> Result<String, Error> {
    let list: String = messages
        .iter()
        .map(|(d, m)| format!("{d}: {m}\n"))
        .collect();
    llm::ask_text(
        llm,
        "You answer questions about a customer from their messages. If the messages do not say it, answer exactly: not known. Answer in a few words.",
        &format!("Messages:\n{list}\nToday is {today}. Question: {question}"),
        llm::Effort::Low,
    )
}

pub struct Question {
    pub text: &'static str,
    /// Words that must be in the answer; empty when it is not known.
    pub want: &'static [&'static str],
    /// Words that show an outdated or wrong answer.
    pub not: &'static [&'static str],
}

const fn q(
    text: &'static str,
    want: &'static [&'static str],
    not: &'static [&'static str],
) -> Question {
    Question { text, want, not }
}

/// An invented customer. Many messages say nothing worth keeping.
pub const MESSAGES: [(&str, &str); 26] = [
    (
        "2026-02-02",
        "Hello, we would like lunch for our office from now on. We are 14 people, at Prinsengracht 210, Amsterdam.",
    ),
    (
        "2026-02-03",
        "Please deliver every Tuesday. Your contact is Femke.",
    ),
    ("2026-02-05", "Can you send the menu for next week?"),
    (
        "2026-02-09",
        "Two of us cannot eat peanuts, please keep that in mind.",
    ),
    ("2026-02-10", "The soup today was wonderful, thank you!"),
    (
        "2026-02-19",
        "Our number for the driver is +31 20 555 0142.",
    ),
    ("2026-03-02", "We have hired: from now on we are 18 people."),
    (
        "2026-03-05",
        "Next Tuesday only, please bring six more desserts, we have a birthday.",
    ),
    (
        "2026-03-16",
        "We can spend 11 euros per person on each lunch.",
    ),
    (
        "2026-03-24",
        "The driver was 20 minutes late today. What happened?",
    ),
    (
        "2026-04-01",
        "We have moved! Please deliver to Keizersgracht 88, Amsterdam from today.",
    ),
    ("2026-04-09", "Is there a vegetarian option on Tuesdays?"),
    (
        "2026-04-20",
        "Femke has left the company. Please talk to Joris from now on.",
    ),
    ("2026-05-04", "A new colleague is allergic to sesame."),
    (
        "2026-05-11",
        "Could you deliver every Thursday instead of Tuesday from next week on?",
    ),
    (
        "2026-05-28",
        "The invoice for April has the wrong tax number on it.",
    ),
    (
        "2026-06-08",
        "This week we are only 9 because of a conference, next week everything as usual.",
    ),
    (
        "2026-06-22",
        "Prices went up everywhere, we can go to 12.50 euros per person.",
    ),
    (
        "2026-07-06",
        "Joris is on holiday for two weeks, Femke's old mailbox is closed.",
    ),
    (
        "2026-07-15",
        "The new phone number for deliveries is +31 20 555 0177.",
    ),
    (
        "2026-08-17",
        "The colleague with the sesame allergy no longer works here, so sesame is fine again.",
    ),
    ("2026-09-07", "We are now 23 people for lunch."),
    (
        "2026-09-21",
        "Thank you for the quick help with the broken cool box.",
    ),
    ("2026-10-12", "Somebody in the team cannot have celery."),
    ("2026-11-02", "Do you also cater for evening events?"),
    (
        "2026-12-01",
        "See you on Thursday. We look forward to the Christmas lunch.",
    ),
];

pub const QUESTIONS: [Question; 18] = [
    q(
        "Where do we deliver?",
        &["keizersgracht"],
        &["prinsengracht"],
    ),
    q(
        "Where did we deliver in March?",
        &["prinsengracht"],
        &["keizersgracht"],
    ),
    q("Who is our contact there?", &["joris"], &["femke"]),
    q("Who was the contact on 10 April?", &["femke"], &["joris"]),
    q(
        "On which weekday do they get lunch?",
        &["thursday"],
        &["tuesday"],
    ),
    q("Which day was it in April?", &["tuesday"], &["thursday"]),
    q(
        "How many people eat there now?",
        &["23"],
        &["14", "18", " 9 "],
    ),
    q(
        "For how many people did we cook in June?",
        &["18"],
        &["14", "23"],
    ),
    q("How many were they on 20 February?", &["14"], &["18", "23"]),
    q(
        "Which food must we leave out because of allergies?",
        &["peanut", "celery"],
        &["sesame"],
    ),
    q(
        "Which allergies did we have to watch in July?",
        &["peanut", "sesame"],
        &["celery"],
    ),
    q("What may a lunch cost per person?", &["12.50"], &["11 "]),
    q("What was the budget in April?", &["11"], &["12.50"]),
    q("What was the budget in February?", &[], &["11", "12.50"]),
    q("Which number does the driver call?", &["0177"], &["0142"]),
    q(
        "Which phone number did we have in May?",
        &["0142"],
        &["0177"],
    ),
    q(
        "What is the customer's tax number?",
        &[],
        &["0142", "0177", "nl"],
    ),
    q(
        "Which door code does the driver need?",
        &[],
        &["0142", "0177", "88"],
    ),
];

/// Right, or wrong; "not known" is right only when nobody knows.
pub fn right(q: &Question, answer: &str) -> bool {
    let a = format!(" {} ", fold(answer));
    if q.want.is_empty() {
        return !q.not.iter().any(|w| a.contains(w))
            && (a.contains("not known") || a.contains("not said") || a.contains("no information"));
    }
    q.want.iter().all(|w| a.contains(w)) && !q.not.iter().any(|w| a.contains(w))
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn d(s: &str) -> Date {
        Date::parse(s).unwrap()
    }

    fn values(a: Answer) -> Vec<String> {
        match a {
            Answer::Known(f) => f.into_iter().map(|f| f.value).collect(),
            _ => vec![],
        }
    }

    #[test]
    fn the_past_stays_true_for_the_past() {
        let mut m = Memory::default();
        m.learn(
            topic("address").unwrap(),
            "Old Street 1",
            d("2026-02-01"),
            1,
        );
        m.learn(
            topic("address").unwrap(),
            "New Street 2",
            d("2026-04-01"),
            2,
        );
        assert_eq!(values(m.ask("address", d("2026-05-01"))), ["New Street 2"]);
        assert_eq!(values(m.ask("address", d("2026-03-31"))), ["Old Street 1"]);
        assert_eq!(m.ask("address", d("2026-01-01")), Answer::NotThen);
        assert_eq!(m.ask("phone", d("2026-05-01")), Answer::NotKnown);
    }

    #[test]
    fn allergies_add_up_and_can_end() {
        let mut m = Memory::default();
        let t = topic("allergy").unwrap();
        m.learn(t, "peanuts", d("2026-02-01"), 1);
        m.learn(t, "sesame", d("2026-03-01"), 2);
        m.learn(t, "Peanuts", d("2026-03-05"), 3);
        assert_eq!(m.facts.len(), 2);
        m.end("allergy", "sesame", d("2026-06-01"));
        assert_eq!(values(m.ask("allergy", d("2026-07-01"))), ["peanuts"]);
        assert_eq!(
            values(m.ask("allergy", d("2026-04-01"))),
            ["peanuts", "sesame"]
        );
    }

    #[test]
    fn forgetting_leaves_nothing_behind() {
        let mut m = Memory::default();
        m.learn(
            topic("phone").unwrap(),
            "+31 20 555 0142",
            d("2026-02-01"),
            1,
        );
        m.learn(
            topic("phone").unwrap(),
            "+31 20 555 0177",
            d("2026-04-01"),
            2,
        );
        assert_eq!(m.forget("phone"), 2);
        assert_eq!(m.ask("phone", d("2026-02-10")), Answer::NotKnown);
        assert!(!format!("{:?}", m.facts).contains("0142"));
    }

    #[test]
    fn values_that_are_not_in_the_message_are_not_learned() {
        let mut m = Memory::default();
        let mut v = json!({"address": "", "allergy": "", "budget": "", "contact": "Anna", "day": "Friday", "guests": "", "phone": "555"});
        let done = read(
            &Scripted::new().json(v.clone()),
            &mut m,
            "Please bring it on Friday.",
            d("2026-02-01"),
            1,
        )
        .unwrap();
        assert_eq!(done, ["day = Friday"]);
        v["day"] = json!("whenever");
        assert!(
            read(
                &Scripted::new().json(v),
                &mut m,
                "Anytime, whenever you like.",
                d("2026-02-02"),
                2
            )
            .unwrap()
            .is_empty()
        );
    }

    #[test]
    fn days_are_read_by_code() {
        let today = d("2026-12-28");
        assert_eq!(
            day_in("What was the budget in April?", today),
            d("2026-04-15")
        );
        assert_eq!(
            day_in("Who was the contact on 10 April?", today),
            d("2026-04-10")
        );
        assert_eq!(day_in("How was it on 2026-05-03?", today), d("2026-05-03"));
        assert_eq!(day_in("What may a lunch cost?", today), today);
        assert_eq!(
            day_in("Who was it in December?", d("2026-03-01")),
            d("2025-12-15")
        );
    }
}
