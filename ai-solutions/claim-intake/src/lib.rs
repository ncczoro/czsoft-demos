//! Turns the first message about a loss into a complete insurance claim file.
//!
//! A language model copies the facts out of the message, each with the customer's own words. Code
//! looks up the policy, checks dates, cover and deductible, lists the papers still missing and
//! writes the reply from fixed sentences. Nothing here accepts or refuses a claim: that is for a person.

use czai::date::Date;
use czai::llm::{self, Error, Llm};
use czai::text::{cents, contains_quote, numbers_in, words};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Loss {
    Water,
    Fire,
    Theft,
    Glass,
    Storm,
    Other,
}

pub const LOSSES: [(&str, Loss); 6] = [
    ("water", Loss::Water),
    ("fire", Loss::Fire),
    ("theft", Loss::Theft),
    ("glass", Loss::Glass),
    ("storm", Loss::Storm),
    ("other", Loss::Other),
];

pub struct Policy {
    pub number: &'static str,
    pub holder: &'static str,
    pub from: &'static str,
    pub to: &'static str,
    pub covers: &'static [Loss],
    pub deductible: i64,
    /// Losses must be reported within this many days.
    pub report_within: i64,
}

/// Invented policies.
pub const POLICIES: [Policy; 5] = [
    Policy {
        number: "HH-20418",
        holder: "Maria Silva",
        from: "2026-01-01",
        to: "2026-12-31",
        covers: &[Loss::Water, Loss::Fire, Loss::Theft, Loss::Storm],
        deductible: 25_000,
        report_within: 14,
    },
    Policy {
        number: "HH-31977",
        holder: "Tom Becker",
        from: "2026-12-10",
        to: "2027-12-09",
        covers: &[Loss::Water, Loss::Fire, Loss::Glass],
        deductible: 15_000,
        report_within: 14,
    },
    Policy {
        number: "BR-55120",
        holder: "Example Bakery Ltd",
        from: "2025-07-01",
        to: "2027-06-30",
        covers: &[
            Loss::Water,
            Loss::Fire,
            Loss::Theft,
            Loss::Glass,
            Loss::Storm,
        ],
        deductible: 50_000,
        report_within: 7,
    },
    Policy {
        number: "HH-40263",
        holder: "Aiko Tanaka",
        from: "2024-03-15",
        to: "2025-03-14",
        covers: &[Loss::Water, Loss::Fire],
        deductible: 20_000,
        report_within: 14,
    },
    Policy {
        number: "BR-60881",
        holder: "Sample Cycles GmbH",
        from: "2026-04-01",
        to: "2027-03-31",
        covers: &[Loss::Theft, Loss::Fire, Loss::Glass],
        deductible: 100_000,
        report_within: 7,
    },
];

/// The facts in the message. A fact without a true quote is missing, never guessed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Claim {
    pub policy: Option<String>,
    pub date: Option<Date>,
    pub loss: Option<Loss>,
    /// In cents.
    pub amount: Option<i64>,
    pub police: Option<bool>,
    pub photos: Option<bool>,
    pub injured: Option<bool>,
    pub refused: Vec<String>,
}

const SYSTEM: &str = "You copy facts out of a customer's first message about a loss. For each field give answer and proof: the \
customer's own words that say it, copied character for character. If the message does not say it, answer with an empty text and an \
empty proof. policy: the policy number. day: the customer's own words for the day the loss happened, such as \"last Friday\" or \
\"3 May\"; do not work out the date. loss: what caused the damage: water (burst or leaking pipe, machine), fire, theft (also \
burglary), glass (only a broken pane), storm (wind, hail, fallen tree), other. amount: the customer's estimate, only digits. police: \
yes or no, whether it was reported to the police. photos: yes or no, whether pictures are attached or were taken. injured: yes or no, \
whether a person was hurt.";

const FIELDS: [&str; 7] = [
    "policy", "day", "loss", "amount", "police", "photos", "injured",
];

fn schema() -> Value {
    let text = json!({"type": "string"});
    let mut properties = serde_json::Map::new();
    for f in FIELDS {
        let answer = match f {
            "loss" => {
                json!({"type": "string", "enum": ["water", "fire", "theft", "glass", "storm", "other", ""]})
            }
            "police" | "photos" | "injured" => json!({"type": "string", "enum": ["yes", "no", ""]}),
            _ => text.clone(),
        };
        properties.insert(f.into(), json!({"type": "object", "properties": {"answer": answer, "proof": text}, "required": ["answer", "proof"], "additionalProperties": false}));
    }
    json!({"type": "object", "properties": properties, "required": FIELDS, "additionalProperties": false})
}

pub fn read(llm: &dyn Llm, message: &str, sent: Date) -> Result<Claim, Error> {
    let v = llm::ask_json(llm, SYSTEM, message, &schema())?;
    let mut c = Claim::default();
    for f in FIELDS {
        let answer = v[f]["answer"].as_str().unwrap_or_default().trim();
        let proof = v[f]["proof"].as_str().unwrap_or_default().trim();
        if answer.is_empty() {
            continue;
        }
        let yes = Some(answer == "yes");
        let kept = contains_quote(message, proof)
            && match f {
                "policy" => {
                    c.policy =
                        known_number(answer).filter(|p| known_number(proof).as_ref() == Some(p));
                    c.policy.is_some()
                }
                "day" => {
                    c.date = date_of(proof, sent);
                    c.date.is_some()
                }
                "loss" => {
                    c.loss = LOSSES.iter().find(|(n, _)| *n == answer).map(|(_, l)| *l);
                    c.loss.is_some()
                }
                "amount" => {
                    let n = numbers_in(answer).first().copied();
                    c.amount = n
                        .filter(|n| numbers_in(proof).contains(n))
                        .map(|n| (n * 100.0).round() as i64);
                    c.amount.is_some()
                }
                "police" => {
                    c.police = yes;
                    true
                }
                "photos" => {
                    c.photos = yes;
                    true
                }
                _ => {
                    c.injured = yes;
                    true
                }
            };
        if !kept {
            c.refused.push(format!("{f} \"{answer}\""));
        }
    }
    Ok(c)
}

/// "hh 20418" and "HH-20418" are the same number.
fn known_number(s: &str) -> Option<String> {
    let bare = |s: &str| {
        s.chars()
            .filter(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_uppercase()
    };
    POLICIES
        .iter()
        .map(|p| p.number)
        .find(|n| bare(s).contains(&bare(n)))
        .map(Into::into)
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
const WEEKDAYS: [&str; 7] = [
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

/// The day meant by "last night", "on Friday", "three days ago", "3 May" or "3 May 2026" in a message
/// sent on `sent`. Never a day in the future, and nothing if the words leave it open.
pub fn date_of(said: &str, sent: Date) -> Option<Date> {
    let w = words(said);
    let has = |x: &str| w.iter().any(|y| y == x);
    let numbers: Vec<i64> = w
        .iter()
        .filter_map(|x| x.trim_end_matches(char::is_alphabetic).parse().ok())
        .collect();
    if let Some(month) = MONTHS
        .iter()
        .position(|m| w.iter().any(|x| x.len() >= 3 && m.starts_with(x.as_str())))
    {
        let day = *numbers.iter().find(|n| (1..=31).contains(*n))? as u32;
        let year = numbers
            .iter()
            .find(|n| **n > 1900)
            .map_or(sent.year, |n| *n as i32);
        let date = Date::new(year, month as u32 + 1, day)?;
        // "28 December" in a letter of January is last year's.
        return if date > sent {
            Date::new(year - 1, month as u32 + 1, day)
        } else {
            Some(date)
        };
    }
    if let Some(day) = WEEKDAYS.iter().position(|x| has(x)) {
        let ago = (i64::from(sent.weekday()) - day as i64).rem_euclid(7);
        return Some(sent.add_days(if ago == 0 { -7 } else { -ago }));
    }
    if has("yesterday") || (has("last") && has("night")) {
        return Some(sent.add_days(-1));
    }
    if has("today") || has("tonight") || (has("this") && has("morning")) {
        return Some(sent);
    }
    let count = [
        "zero", "one", "two", "three", "four", "five", "six", "seven",
    ]
    .iter()
    .position(|x| has(x))
    .map(|n| n as i64);
    let ago = numbers
        .first()
        .copied()
        .or(count)
        .filter(|_| has("ago") && (has("days") || has("day")))?;
    Some(sent.add_days(-ago))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Route {
    /// Everything is there: straight to an assessor.
    Assess,
    /// Ask the customer for what is missing.
    Ask,
    /// Something does not fit the policy, or a person was hurt: a claims handler reads it first.
    Handler,
}

#[derive(Debug, PartialEq)]
pub struct File {
    pub route: Route,
    /// Why a handler has to look.
    pub notes: Vec<String>,
    /// What to ask the customer for.
    pub missing: Vec<&'static str>,
    /// Estimate minus deductible, in cents.
    pub at_most: Option<i64>,
}

/// Applies the policy. All dates and sums are compared here, not by the model.
pub fn file(c: &Claim, sent: Date) -> File {
    let mut notes = Vec::new();
    let mut missing = Vec::new();
    let policy = c
        .policy
        .as_ref()
        .and_then(|n| POLICIES.iter().find(|p| p.number == n));
    if policy.is_none() {
        missing.push("your policy number");
    }
    if c.date.is_none() {
        missing.push("the day it happened");
    }
    if c.loss.is_none() {
        missing.push("what caused the damage");
    }
    if c.amount.is_none() {
        missing.push("a rough estimate of the damage");
    }
    if c.photos != Some(true) {
        missing.push("photos of the damage");
    }
    if c.loss == Some(Loss::Theft) && c.police != Some(true) {
        missing.push("the police report number");
    }
    if c.injured == Some(true) {
        notes.push("a person was hurt".into());
    }
    let mut at_most = None;
    if let (Some(p), Some(date)) = (policy, c.date) {
        let (from, to) = (
            Date::parse(p.from).expect("a date"),
            Date::parse(p.to).expect("a date"),
        );
        if date < from || date > to {
            notes.push(format!(
                "the policy ran from {from} to {to}, the loss was on {date}"
            ));
        } else if from.until(date) < 14 {
            notes.push(format!(
                "the policy had started only {} days before the loss",
                from.until(date)
            ));
        }
        if date.until(sent) > p.report_within {
            notes.push(format!(
                "reported after {} days, the policy asks for {}",
                date.until(sent),
                p.report_within
            ));
        }
    }
    if let (Some(p), Some(loss)) = (policy, c.loss) {
        if !p.covers.contains(&loss) {
            notes.push(format!("{loss:?} is not among the covered causes").to_lowercase());
        }
        at_most = c.amount.map(|a| (a - p.deductible).max(0));
        if at_most == Some(0) {
            notes.push(format!(
                "the estimate is below the deductible of {}",
                cents(p.deductible)
            ));
        }
    }
    let route = match (notes.is_empty(), missing.is_empty()) {
        (false, _) => Route::Handler,
        (true, false) => Route::Ask,
        (true, true) => Route::Assess,
    };
    File {
        route,
        notes,
        missing,
        at_most,
    }
}

/// The reply to the customer: fixed sentences, no promise.
pub fn reply(c: &Claim, f: &File) -> String {
    let mut out = String::from("Thank you for telling us. We have opened a claim");
    if let Some(p) = &c.policy {
        out += &format!(" for policy {p}");
    }
    out += ".";
    if !f.missing.is_empty() {
        out += &format!(" To go on we need: {}.", f.missing.join(", "));
    }
    out += match f.route {
        Route::Handler => " A colleague will read your message today and call you.",
        _ => " Please keep damaged items until we have seen them.",
    };
    out
}

pub struct Sample {
    pub sent: &'static str,
    pub text: &'static str,
    pub claim: (&'static str, &'static str, Loss, i64),
    pub route: Route,
}

/// Invented messages; claim is (policy, date, cause, estimate), empty or 0 when not said.
pub const SAMPLES: [Sample; 12] = [
    Sample {
        sent: "2026-12-18",
        route: Route::Assess,
        claim: ("HH-20418", "2026-12-17", Loss::Water, 1800),
        text: "Hello, my name is Maria Silva, policy HH-20418. Yesterday the hose of the washing machine burst and the kitchen floor is ruined. The carpenter says about 1800 euros. Photos are attached. Nobody was hurt.",
    },
    Sample {
        sent: "2026-12-21",
        route: Route::Handler,
        claim: ("HH-31977", "2026-12-19", Loss::Water, 950),
        text: "Hi, pipe under the bathroom sink leaked on Saturday, wall is soaked. My policy number is hh 31977. I took pictures. The painter wants 950 EUR. Tom Becker",
    },
    Sample {
        sent: "2026-11-05",
        route: Route::Ask,
        claim: ("BR-55120", "2026-11-04", Loss::Theft, 3200),
        text: "Our bakery was broken into last night. The till and two tablets are gone, we reckon 3,200 in all. Policy BR-55120. We have not been to the police yet. Pictures of the door are attached.",
    },
    Sample {
        sent: "2026-12-02",
        route: Route::Handler,
        claim: ("HH-40263", "2026-11-28", Loss::Fire, 4100),
        text: "Dear Sir or Madam, on 28 November 2026 a candle set fire to our curtains and the sofa. We put it out ourselves, no one was injured. I estimate 4100. My contract is HH-40263. I am sending photos with this mail. Regards, Aiko Tanaka",
    },
    Sample {
        sent: "2026-10-15",
        route: Route::Ask,
        claim: ("", "2026-10-13", Loss::Storm, 0),
        text: "The storm on Tuesday tore tiles off my roof and rain came in. What do I have to do now? I do not have the policy at hand.",
    },
    Sample {
        sent: "2026-09-22",
        route: Route::Handler,
        claim: ("BR-60881", "2026-09-20", Loss::Storm, 7600),
        text: "Policy BR-60881, Sample Cycles. Hail on 20 September broke through the roof of our store room and damaged eleven bicycles, loss around 7600 euros. Pictures attached.",
    },
    Sample {
        sent: "2026-09-30",
        route: Route::Handler,
        claim: ("BR-60881", "2026-09-29", Loss::Glass, 640),
        text: "Someone kicked a football through our shop window yesterday. New pane costs 640 according to the glazier. Contract BR-60881. I have photos.",
    },
    Sample {
        sent: "2026-08-24",
        route: Route::Handler,
        claim: ("BR-55120", "2026-08-10", Loss::Water, 2750),
        text: "We only noticed now that the dishwasher hose came off on 10 August while we were on holiday. The floor of the bakery has to be replaced, 2,750 according to the quote. BR-55120. Photos attached, nobody hurt.",
    },
    Sample {
        sent: "2026-07-13",
        route: Route::Handler,
        claim: ("BR-55120", "2026-07-13", Loss::Fire, 12000),
        text: "Urgent: oven caught fire this morning, fire brigade was here. One employee burned her hand and is at the doctor. Damage maybe 12,000. Policy BR-55120. Photos will follow.",
    },
    Sample {
        sent: "2026-06-08",
        route: Route::Assess,
        claim: ("HH-20418", "2026-06-05", Loss::Theft, 1150),
        text: "My bicycle was stolen from the locked cellar on Friday. It cost 1150 euros, receipt and pictures are attached. I went to the police, report 2026/8841. Policy HH-20418, Maria Silva",
    },
    Sample {
        sent: "2026-05-11",
        route: Route::Ask,
        claim: ("HH-20418", "2026-05-11", Loss::Fire, 0),
        text: "Policy HH-20418. The toaster burned this morning and the kitchen cupboards are black. I cannot say yet what it will cost. No one is hurt. Should I send pictures?",
    },
    Sample {
        sent: "2026-04-20",
        route: Route::Assess,
        claim: ("BR-60881", "2026-04-17", Loss::Theft, 5400),
        text: "Three e-bikes stolen out of our showroom on 17 April 2026, purchase value 5,400. The police have the case under number 77-1204. Policy BR-60881. See attached photos of the broken lock.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn d(s: &str) -> Date {
        Date::parse(s).unwrap()
    }

    fn claim(policy: &str, date: &str, loss: Loss, amount: i64) -> Claim {
        Claim {
            policy: Some(policy.into()),
            date: Date::parse(date),
            loss: Some(loss),
            amount: Some(amount * 100),
            police: Some(true),
            photos: Some(true),
            injured: None,
            refused: vec![],
        }
    }

    #[test]
    fn the_policy_is_applied_by_code() {
        let ok = file(
            &claim("HH-20418", "2026-06-05", Loss::Theft, 1150),
            d("2026-06-08"),
        );
        assert_eq!((ok.route, ok.at_most), (Route::Assess, Some(90_000)));
        let note = |c: Claim, sent: &str| file(&c, d(sent)).notes.join("; ");
        assert!(
            note(
                claim("HH-31977", "2026-12-19", Loss::Water, 950),
                "2026-12-21"
            )
            .contains("only 9 days")
        );
        assert!(
            note(
                claim("HH-40263", "2026-11-28", Loss::Fire, 4100),
                "2026-12-02"
            )
            .contains("ran from")
        );
        assert!(
            note(
                claim("BR-60881", "2026-09-20", Loss::Storm, 7600),
                "2026-09-22"
            )
            .contains("not among")
        );
        assert!(
            note(
                claim("BR-60881", "2026-09-29", Loss::Glass, 640),
                "2026-09-30"
            )
            .contains("below the deductible")
        );
        assert!(
            note(
                claim("BR-55120", "2026-08-10", Loss::Water, 2750),
                "2026-08-24"
            )
            .contains("after 14 days")
        );
    }

    #[test]
    fn missing_facts_are_asked_for_and_nothing_is_promised() {
        let mut c = claim("BR-55120", "2026-11-04", Loss::Theft, 3200);
        c.police = Some(false);
        c.amount = None;
        let f = file(&c, d("2026-11-05"));
        assert_eq!(
            (f.route, f.missing.as_slice()),
            (
                Route::Ask,
                &["a rough estimate of the damage", "the police report number"][..]
            )
        );
        let text = reply(&c, &f);
        assert!(
            text.contains("police report number")
                && !text.contains("pay")
                && !text.contains("cover")
        );
        assert_eq!(file(&Claim::default(), d("2026-11-05")).missing.len(), 5);
    }

    #[test]
    fn the_customers_words_become_a_date() {
        let on = |said: &str, sent: &str| {
            date_of(said, d(sent))
                .map(|x| x.to_string())
                .unwrap_or_default()
        };
        // 21 December 2026 is a Monday.
        assert_eq!(on("leaked on Saturday", "2026-12-21"), "2026-12-19");
        assert_eq!(on("last Monday", "2026-12-21"), "2026-12-14");
        assert_eq!(on("broken into last night", "2026-11-05"), "2026-11-04");
        assert_eq!(on("this morning", "2026-07-13"), "2026-07-13");
        assert_eq!(on("three days ago", "2026-03-02"), "2026-02-27");
        assert_eq!(on("on 28 November 2026", "2026-12-02"), "2026-11-28");
        assert_eq!(on("Dec 28th", "2027-01-04"), "2026-12-28");
        assert_eq!(on("a while back", "2026-12-21"), "");
        assert_eq!(on("30 February", "2026-12-21"), "");
    }

    #[test]
    fn invented_facts_are_refused() {
        let message = "Policy HH-20418. A pipe burst on Friday, about 900 euros.";
        let f = |v: &str, q: &str| json!({"answer": v, "proof": q});
        let answer = |day: &str, amount: &str, policy: &str| {
            Scripted::new().json(json!({
                "policy": f(policy, "Policy HH-20418"), "day": f(day, day), "loss": f("water", "A pipe burst"),
                "amount": f(amount, "about 900 euros"), "police": f("yes", "reported to the police"), "photos": f("", ""), "injured": f("", "")
            }))
        };
        let c = read(
            &answer("on Friday", "900", "HH-20418"),
            message,
            d("2026-06-08"),
        )
        .unwrap();
        assert_eq!(
            (c.date, c.amount, c.police),
            (Some(d("2026-06-05")), Some(90_000), None)
        );
        assert_eq!(c.refused, ["police \"yes\""]);
        let c = read(
            &answer("on Thursday", "9000", "HH-31977"),
            message,
            d("2026-06-08"),
        )
        .unwrap();
        assert_eq!((c.policy, c.date, c.amount), (None, None, None));
    }

    #[test]
    fn the_expected_routes_follow_from_the_expected_facts() {
        for s in &SAMPLES {
            let (policy, date, loss, amount) = s.claim;
            let mut c = claim(policy, date, loss, amount);
            c.policy = known_number(policy);
            c.amount = (amount > 0).then_some(amount * 100);
            c.police = Some(!s.text.contains("not been to the police"));
            c.photos = Some(
                s.text.to_lowercase().contains("photos are")
                    || s.text.contains("ttached")
                    || s.text.contains("took pictures")
                    || s.text.contains("have photos")
                    || s.text.contains("photos with"),
            );
            c.injured = Some(s.text.contains("burned her hand"));
            assert_eq!(file(&c, d(s.sent)).route, s.route, "{}", s.text);
        }
    }
}
