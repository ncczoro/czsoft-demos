//! "Please send me all my data": finds everything about one person, and nothing about the others.
//!
//! A language model reads the e-mail: what is asked, and which names and numbers stand in it. Code
//! searches four systems, follows the links between them, keeps people with the same name apart, blacks
//! out other people in the copy, keeps what the law demands, and works out the deadline.

pub mod data;

use czai::date::Date;
use czai::llm::{self, Error, Llm};
use czai::text::{contains_quote, fold};
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub system: &'static str,
    pub id: &'static str,
    pub name: &'static str,
    pub email: &'static str,
    pub phone: &'static str,
    /// Customer number, where the system knows it.
    pub customer: &'static str,
    /// Order number, which links orders, invoices and tickets.
    pub order: &'static str,
    pub date: &'static str,
    pub text: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asks {
    Copy,
    Delete,
    Correct,
    /// Stop using the data for advertising.
    NoAds,
    /// Not a request about personal data.
    Other,
}

/// What stands in the e-mail.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub asks: Asks,
    /// Address the e-mail came from: the only thing that is known for sure.
    pub from: String,
    pub name: String,
    /// Further addresses, phone, customer and order numbers the sender names.
    pub claims: Vec<String>,
}

fn digits(s: &str) -> String {
    let d: String = s.chars().filter(char::is_ascii_digit).collect();
    // +49 151 ... and 0151 ... are the same phone.
    d.trim_start_matches('0').into()
}

/// E-mail addresses, phone, customer and order numbers in a text, found by their form.
pub fn identifiers(text: &str) -> Vec<String> {
    let mut out: Vec<String> = text
        .split(|c: char| c.is_whitespace() || ",;:()<>\"".contains(c))
        .map(|w| w.trim_matches(|c: char| ".!?'".contains(c)))
        .filter(|w| {
            let mail = w.contains('@') && w.split('@').nth(1).is_some_and(|d| d.contains('.'));
            let number = (w.starts_with("C-") || w.starts_with("O-"))
                && w[2..].chars().all(|c| c.is_ascii_digit())
                && w.len() > 3;
            mail || number
        })
        .map(str::to_lowercase)
        .collect();
    // Phone numbers: a run of digits, spaces and signs with at least eight digits.
    for run in text.split(|c: char| !(c.is_ascii_digit() || " +-/()".contains(c))) {
        if digits(run).len() >= 8 {
            out.push(run.trim().into());
        }
    }
    out.dedup();
    out
}

/// The model says what is asked and copies the name; code finds the numbers.
pub fn read(llm: &dyn Llm, from: &str, text: &str) -> Result<Request, Error> {
    let schema = json!({
        "type": "object",
        "properties": {
            "a_because": {"type": "string", "maxLength": 160},
            "asks": {"type": "string", "enum": ["copy of the data", "deletion", "correction", "no advertising", "something else"]},
            "name": {"type": "string", "maxLength": 60},
        },
        "required": ["a_because", "asks", "name"],
        "additionalProperties": false,
    });
    let user = format!(
        "E-mail:\n{text}\n\na_because: what the sender wants, in a few words.\n\
         asks: \"copy of the data\" = wants to know or receive what is stored about them. \"deletion\" = wants the data or the account removed. \
         \"correction\" = something stored is wrong and should be changed. \"no advertising\" = only wants no more newsletters or advertising. \
         \"something else\" = everything that is not about stored personal data, such as an order, a complaint or an offer.\n\
         name: the full name of the sender as written, or empty."
    );
    let v = match llm::ask_json(
        llm,
        "You sort e-mails that arrive at the data protection desk of a shop.",
        &user,
        &schema,
    ) {
        Ok(v) => v,
        // Nobody may miss a deadline because an answer could not be read.
        Err(Error::Invalid(_)) => json!({"asks": "copy of the data", "name": ""}),
        Err(e) => return Err(e),
    };
    let name = v["name"].as_str().unwrap_or_default().trim();
    let mut claims = identifiers(text);
    claims.retain(|c| !c.eq_ignore_ascii_case(from));
    Ok(Request {
        asks: match v["asks"].as_str() {
            Some("copy of the data") => Asks::Copy,
            Some("deletion") => Asks::Delete,
            Some("correction") => Asks::Correct,
            Some("no advertising") => Asks::NoAds,
            _ => Asks::Other,
        },
        from: from.to_lowercase(),
        name: if contains_quote(text, name) {
            name.into()
        } else {
            String::new()
        },
        claims,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sure {
    /// Linked to the address the e-mail came from.
    Yes,
    /// Linked only to something the sender claims: they have to prove it first.
    AfterProof,
}

#[derive(Clone, Debug)]
pub struct Found {
    /// Position in the list of records.
    pub record: usize,
    pub sure: Sure,
    /// What linked it, for the file.
    pub why: String,
}

/// Follows addresses, phones, customer and order numbers from record to record. A name alone never links.
fn follow(records: &[Record], start: &[String]) -> Vec<(usize, String)> {
    let mut keys: BTreeSet<String> = start.iter().map(|s| key(s)).collect();
    let mut out: Vec<(usize, String)> = Vec::new();
    loop {
        let mut grown = false;
        for (i, r) in records.iter().enumerate() {
            if out.iter().any(|(j, _)| *j == i) {
                continue;
            }
            let mine = [r.email, r.phone, r.customer, r.order];
            if let Some(k) = mine
                .iter()
                .filter(|k| !k.is_empty())
                .find(|k| keys.contains(&key(k)))
            {
                out.push((i, k.to_string()));
                keys.extend(mine.iter().filter(|k| !k.is_empty()).map(|k| key(k)));
                grown = true;
            }
        }
        if !grown {
            return out;
        }
    }
}

fn key(s: &str) -> String {
    let d = digits(s);
    if s.contains('@') || s.starts_with(['C', 'c', 'O', 'o']) || d.len() < 8 {
        s.to_lowercase()
    } else {
        // The last nine digits: with or without the country code.
        d[d.len().saturating_sub(9)..].into()
    }
}

pub fn search(records: &[Record], r: &Request) -> Vec<Found> {
    let sure = follow(records, std::slice::from_ref(&r.from));
    let mut out: Vec<Found> = sure
        .iter()
        .map(|(i, why)| Found {
            record: *i,
            sure: Sure::Yes,
            why: why.clone(),
        })
        .collect();
    for (i, why) in follow(records, &r.claims) {
        if !out.iter().any(|f| f.record == i) {
            out.push(Found {
                record: i,
                sure: Sure::AfterProof,
                why,
            });
        }
    }
    out.sort_by_key(|f| f.record);
    out
}

/// Black bars over everyone else: their names, addresses and phones, wherever they are known from.
pub fn redact(records: &[Record], own: &[usize], text: &str) -> String {
    let own: Vec<&Record> = own.iter().map(|i| &records[*i]).collect();
    let mut out = text.to_string();
    let mut others: Vec<&str> = data::STAFF.to_vec();
    others.extend(
        records
            .iter()
            .filter(|r| !own.contains(r))
            .flat_map(|r| [r.name, r.email, r.phone]),
    );
    let mine = |s: &str| {
        own.iter()
            .any(|r| fold(r.name) == fold(s) || r.email == s || r.phone == s)
    };
    others.retain(|o| !o.is_empty() && !mine(o));
    others.sort_by_key(|o| std::cmp::Reverse(o.len()));
    for o in others {
        out = out.replace(o, "█████");
        // Also the first name alone, as people write it in tickets.
        if let Some(first) = o.split(' ').next().filter(|f| {
            f.len() > 2 && !f.contains('@') && !own.iter().any(|r| r.name.starts_with(f))
        }) {
            out = whole_word(&out, first);
        }
    }
    // Addresses and phones of people who are in no system.
    for id in identifiers(&out) {
        if !own.iter().any(|r| {
            [r.email, r.phone, r.customer, r.order]
                .iter()
                .any(|k| !k.is_empty() && key(k) == key(&id))
        }) {
            out = out.replace(&id, "█████");
        }
    }
    out
}

fn whole_word(text: &str, word: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find(word) {
        let (before, after) = (&rest[..i], &rest[i + word.len()..]);
        let edge = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
        out.push_str(before);
        out.push_str(
            if edge(before.chars().last()) && edge(after.chars().next()) {
                "█████"
            } else {
                word
            },
        );
        rest = after;
    }
    out + rest
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Delete,
    /// Kept because tax law demands it, but locked for every other use.
    Lock(Date),
}

/// Invoices are kept ten years from the end of their year; everything else goes.
pub fn fate(r: &Record, today: Date) -> Fate {
    let Some(d) = Date::parse(r.date).filter(|_| r.system == "Invoices") else {
        return Fate::Delete;
    };
    match Date::new(d.year + 10, 12, 31) {
        Some(end) if end >= today => Fate::Lock(end),
        _ => Fate::Delete,
    }
}

/// The same day of the month some months later, or the last day of a shorter month.
pub fn months_later(d: Date, months: u32) -> Date {
    let m = d.month - 1 + months;
    let (year, month) = (d.year + (m / 12) as i32, m % 12 + 1);
    let day = d.day.min(czai::date::days_in_month(year, month));
    Date::new(year, month, day).unwrap_or(d)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deadline {
    pub answer: Date,
    /// With a reason given before the first deadline.
    pub longest: Date,
}

/// GDPR: one month, two more for difficult cases. California: 45 days, 45 more.
pub fn deadline(received: Date, california: bool) -> Deadline {
    if california {
        Deadline {
            answer: received.add_days(45),
            longest: received.add_days(90),
        }
    } else {
        Deadline {
            answer: months_later(received, 1),
            longest: months_later(received, 3),
        }
    }
}

pub struct Mail {
    pub from: &'static str,
    pub text: &'static str,
    pub asks: Asks,
    /// Records that may be handed over or deleted at once.
    pub sure: &'static [&'static str],
    /// Records that belong to the person only if they prove it.
    pub proof: &'static [&'static str],
}

/// What many people do: search all systems for the name.
pub fn by_name(records: &[Record], name: &str) -> Vec<usize> {
    let n = fold(name);
    (0..records.len())
        .filter(|i| {
            !n.is_empty() && (fold(records[*i].name) == n || fold(records[*i].text).contains(&n))
        })
        .collect()
}

pub fn ids(records: &[Record], found: &[Found], sure: Sure) -> Vec<&'static str> {
    let mut out: Vec<&str> = found
        .iter()
        .filter(|f| f.sure == sure)
        .map(|f| records[f.record].id)
        .collect();
    out.sort_unstable();
    out
}

/// For other programs: the file that shows what was done and why.
pub fn protocol(records: &[Record], r: &Request, found: &[Found], d: Deadline) -> Value {
    json!({
        "from": r.from,
        "asks": format!("{:?}", r.asks),
        "answer_by": d.answer.to_string(),
        "at_the_latest": d.longest.to_string(),
        "records": found.iter().map(|f| json!({"id": records[f.record].id, "system": records[f.record].system, "linked_by": f.why, "needs_proof": f.sure == Sure::AfterProof})).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::data::*;
    use super::*;
    use czai::llm::Scripted;

    fn d(s: &str) -> Date {
        Date::parse(s).unwrap()
    }

    #[test]
    fn the_right_records_for_every_mail_in_the_samples() {
        for m in MAILS.iter().chain(&UNSEEN) {
            let r = Request {
                asks: m.asks,
                from: m.from.into(),
                name: String::new(),
                claims: identifiers(m.text)
                    .into_iter()
                    .filter(|c| c != m.from)
                    .collect(),
            };
            let found = search(&RECORDS, &r);
            assert_eq!(ids(&RECORDS, &found, Sure::Yes), m.sure, "{}", m.text);
            assert_eq!(
                ids(&RECORDS, &found, Sure::AfterProof),
                m.proof,
                "{}",
                m.text
            );
        }
    }

    #[test]
    fn nothing_about_others_is_left_in_a_copy() {
        for m in MAILS.iter().chain(&UNSEEN) {
            let r = Request {
                asks: m.asks,
                from: m.from.into(),
                name: String::new(),
                claims: vec![],
            };
            let own: Vec<usize> = search(&RECORDS, &r).iter().map(|f| f.record).collect();
            for i in &own {
                let text = redact(&RECORDS, &own, RECORDS[*i].text);
                for other in RECORDS
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| !own.contains(j))
                    .map(|(_, r)| r)
                {
                    let same_name = own.iter().any(|k| RECORDS[*k].name == other.name);
                    for s in [other.email, other.phone] {
                        assert!(s.is_empty() || !text.contains(s), "{text}");
                    }
                    assert!(
                        same_name || other.name.is_empty() || !text.contains(other.name),
                        "{text}"
                    );
                }
                assert!(STAFF.iter().all(|s| !text.contains(s)), "{text}");
            }
        }
    }

    #[test]
    fn a_namesake_is_not_linked() {
        // Two people are called Anna Keller; only the address tells them apart.
        let r = |from: &str| Request {
            asks: Asks::Copy,
            from: from.into(),
            name: "Anna Keller".into(),
            claims: vec![],
        };
        let a = search(&RECORDS, &r("anna.keller@mail.example"));
        let b = search(&RECORDS, &r("a.keller@post.example"));
        assert!(!a.is_empty() && !b.is_empty());
        assert!(a.iter().all(|f| b.iter().all(|g| f.record != g.record)));
        // The usual search for the name mixes them.
        assert!(by_name(&RECORDS, "Anna Keller").len() > a.len());
    }

    #[test]
    fn deadlines_end_on_real_days() {
        let g = |s: &str| deadline(d(s), false);
        assert_eq!(
            (g("2026-12-28").answer, g("2026-12-28").longest),
            (d("2027-01-28"), d("2027-03-28"))
        );
        assert_eq!(
            (g("2027-01-31").answer, g("2027-01-31").longest),
            (d("2027-02-28"), d("2027-04-30"))
        );
        assert_eq!(
            deadline(d("2026-12-28"), true),
            Deadline {
                answer: d("2027-02-11"),
                longest: d("2027-03-28")
            }
        );
    }

    #[test]
    fn invoices_are_locked_and_the_rest_is_deleted() {
        let of = |system: &'static str, date: &'static str| {
            fate(
                &Record {
                    system,
                    date,
                    ..RECORDS[0].clone()
                },
                d("2026-12-28"),
            )
        };
        assert_eq!(of("Invoices", "2024-03-02"), Fate::Lock(d("2034-12-31")));
        assert_eq!(of("Invoices", "2015-03-02"), Fate::Delete);
        assert_eq!(of("Tickets", "2024-03-02"), Fate::Delete);
    }

    #[test]
    fn an_unreadable_answer_is_treated_as_a_request() {
        // A model that answers nonsense must not let a deadline pass.
        let llm = Scripted::new()
            .json(json!({"nonsense": true}))
            .json(json!({"nonsense": true}));
        let r = read(&llm, "x@mail.example", "Hello").unwrap();
        assert_eq!(r.asks, Asks::Copy);
    }

    #[test]
    fn phone_numbers_match_with_and_without_the_country() {
        assert_eq!(key("+49 151 2345 6789"), key("0151 23456789"));
        assert_ne!(key("+49 151 2345 6789"), key("0151 23456780"));
        assert_eq!(
            identifiers("My number is 0151 2345 6789, order O-2041."),
            ["o-2041", "0151 2345 6789"]
        );
    }
}
