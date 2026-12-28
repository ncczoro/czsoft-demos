//! Sorts AI systems by what the EU AI Act asks of them, from a description in plain words.
//!
//! A language model reads the description and answers a few fixed questions, each with the words that
//! prove it. It never sees the law and never names a risk class: the rules, dates and duties are a table
//! and thirty lines of code that a lawyer can read. When two readings disagree, a person decides.

use czai::date::Date;
use czai::llm::{self, Error, Llm};
use czai::text::contains_quote;
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Forbidden,
    /// Annex III: uses that touch people's rights.
    HighRisk,
    /// Annex I: safety parts of products that need approval anyway.
    Product,
}

pub struct Use {
    pub id: &'static str,
    pub kind: Kind,
    pub law: &'static str,
    /// In plain words, for the model and for the report.
    pub means: &'static str,
    /// The same as a question, for the second look.
    question: &'static str,
}

const fn u(
    id: &'static str,
    kind: Kind,
    law: &'static str,
    means: &'static str,
    question: &'static str,
) -> Use {
    Use {
        id,
        kind,
        law,
        means,
        question,
    }
}

/// Regulation (EU) 2024/1689 as changed by Regulation (EU) 2026/1744.
pub const USES: [Use; 21] = [
    u(
        "feelings-at-work",
        Kind::Forbidden,
        "Art. 5(1)(f)",
        "reads the feelings of employees or pupils from their face, voice or body",
        "Does the system watch how employees or pupils feel?",
    ),
    u(
        "face-collection",
        Kind::Forbidden,
        "Art. 5(1)(e)",
        "collects pictures of faces from the internet or from cameras to build a database for recognising people",
        "Does the system collect pictures of faces for a database?",
    ),
    u(
        "social-scoring",
        Kind::Forbidden,
        "Art. 5(1)(c)",
        "gives people points for their behaviour in daily life and treats them worse elsewhere because of it",
        "Does the system give people points for how they behave in daily life?",
    ),
    u(
        "crime-forecast",
        Kind::Forbidden,
        "Art. 5(1)(d)",
        "predicts from character or background alone that a person will commit a crime",
        "Does the system predict who will commit a crime?",
    ),
    u(
        "hidden-influence",
        Kind::Forbidden,
        "Art. 5(1)(a), (b)",
        "uses hidden tricks, or somebody's age, disability or poverty, to push people into harming themselves",
        "Does the system push people into something that harms them?",
    ),
    u(
        "sorting-by-belief",
        Kind::Forbidden,
        "Art. 5(1)(g)",
        "guesses race, religion, politics or sexual orientation from faces or voices",
        "Does the system guess race, religion, politics or sexual orientation?",
    ),
    u(
        "intimate-images",
        Kind::Forbidden,
        "Art. 5(1)(ba), (bb)",
        "makes intimate images of real people without their consent",
        "Does the system make intimate images of real people?",
    ),
    u(
        "recognising-people",
        Kind::HighRisk,
        "Annex III, 1",
        "finds out who somebody is among many people from face, voice or walk",
        "Does the system find out who somebody is from face, voice or walk?",
    ),
    u(
        "infrastructure",
        Kind::HighRisk,
        "Annex III, 2",
        "controls the safety of water, gas, heating, electricity or road traffic",
        "Is the system about water, gas, heating, electricity or traffic?",
    ),
    u(
        "education",
        Kind::HighRisk,
        "Annex III, 3",
        "decides who may study, gives marks, or watches for cheating in exams",
        "Is the system about admission, marks or exams?",
    ),
    u(
        "employment",
        Kind::HighRisk,
        "Annex III, 4",
        "handles job applications, or decides on promotion, dismissal, tasks or the rating of employees",
        "Does the system handle CVs, job applications or the work of employees?",
    ),
    u(
        "public-benefits",
        Kind::HighRisk,
        "Annex III, 5(a)",
        "decides who gets, keeps or loses public benefits or services",
        "Is the system about benefits or services from the state or a city?",
    ),
    u(
        "credit",
        Kind::HighRisk,
        "Annex III, 5(b)",
        "judges whether a person can pay back a loan",
        "Is the system about whether a person can pay back a loan?",
    ),
    u(
        "life-health-insurance",
        Kind::HighRisk,
        "Annex III, 5(c)",
        "sets the risk or the price of a person's life or health insurance",
        "Is the system about life or health insurance?",
    ),
    u(
        "emergency-calls",
        Kind::HighRisk,
        "Annex III, 5(d)",
        "sorts emergency calls or patients by how urgent they are",
        "Is the system about how urgent emergency calls or patients are?",
    ),
    u(
        "police",
        Kind::HighRisk,
        "Annex III, 6",
        "helps the police judge people, evidence or the risk of crime",
        "Does the system help the police or a prosecutor?",
    ),
    u(
        "migration",
        Kind::HighRisk,
        "Annex III, 7",
        "helps decide on asylum, visas or border checks",
        "Is the system about asylum, visas or border checks?",
    ),
    u(
        "justice",
        Kind::HighRisk,
        "Annex III, 8(a)",
        "helps a court or an arbitrator decide a case",
        "Does the system help a court or an arbitrator with a decision?",
    ),
    u(
        "elections",
        Kind::HighRisk,
        "Annex III, 8(b)",
        "is meant to influence how people vote",
        "Is the system meant to change how people vote?",
    ),
    u(
        "medical-device",
        Kind::Product,
        "Annex I",
        "is part of a medical device: finds, measures or treats an illness",
        "Does the system find, measure or treat an illness?",
    ),
    u(
        "machine-safety",
        Kind::Product,
        "Annex I",
        "keeps people safe at a machine, lift, toy or vehicle, for example by stopping it",
        "Does the system keep people safe at a machine, lift, toy or vehicle?",
    ),
];

pub fn find(id: &str) -> Option<&'static Use> {
    USES.iter().find(|u| u.id == id)
}

/// What the description says. `None`: two readings disagree, or it does not say.
#[derive(Clone, Debug, PartialEq)]
pub struct Facts {
    pub in_eu: Option<bool>,
    pub use_id: Option<&'static str>,
    /// The model is sure that none of the uses fits.
    pub no_use: bool,
    /// Copies or sorts for a person who then looks at every case, without rating anybody.
    pub helper_only: Option<bool>,
    pub talks: bool,
    pub makes_media: bool,
    /// The words that led to each answer.
    pub proof: Vec<(&'static str, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tier {
    Forbidden,
    HighRisk,
    /// A high-risk use, but perhaps exempt under Art. 6(3).
    ExemptIfDocumented,
    Transparency,
    Minimal,
    Outside,
    AskAPerson,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Duty {
    pub from: Date,
    pub law: &'static str,
    pub what: &'static str,
}

pub struct Verdict {
    pub tier: Tier,
    pub duties: Vec<Duty>,
}

fn duty(y: i32, m: u32, d: u32, law: &'static str, what: &'static str) -> Duty {
    Duty {
        from: Date::new(y, m, d).expect("a date of the law"),
        law,
        what,
    }
}

/// The law. No model takes part in this.
pub fn judge(f: &Facts) -> Verdict {
    match f.in_eu {
        Some(false) => {
            return Verdict {
                tier: Tier::Outside,
                duties: vec![],
            };
        }
        None => {
            return Verdict {
                tier: Tier::AskAPerson,
                duties: vec![],
            };
        }
        Some(true) => {}
    }
    let mut duties = Vec::new();
    if f.talks {
        duties.push(duty(
            2026,
            8,
            2,
            "Art. 50(1)",
            "tell people that they are dealing with a machine, unless it is obvious",
        ));
    }
    if f.makes_media {
        duties.push(duty(
            2026,
            8,
            2,
            "Art. 50(2)",
            "mark pictures, sound and video so that software can tell they are generated",
        ));
        duties.push(duty(2026, 8, 2, "Art. 50(4)", "say so openly when they show real people, places or events that never happened that way"));
    }
    let light = if duties.is_empty() {
        Tier::Minimal
    } else {
        Tier::Transparency
    };
    let tier = match f.use_id.and_then(find) {
        None if f.no_use => light,
        None => Tier::AskAPerson,
        Some(u) => match u.kind {
            Kind::Forbidden => {
                let from = if u.id == "intimate-images" {
                    (2026, 12, 2)
                } else {
                    (2025, 2, 2)
                };
                duties = vec![duty(
                    from.0,
                    from.1,
                    from.2,
                    u.law,
                    "stop: this use is forbidden, with narrow exceptions a lawyer must confirm",
                )];
                Tier::Forbidden
            }
            Kind::HighRisk => match f.helper_only {
                None => Tier::AskAPerson,
                Some(true) => {
                    duties.push(duty(
                        2027,
                        12,
                        2,
                        "Art. 6(4), 49(2)",
                        "write down why it is not high-risk and register it before use",
                    ));
                    Tier::ExemptIfDocumented
                }
                Some(false) => {
                    duties.push(duty(2027, 12, 2, "Art. 9 to 15, 43, 49", "who builds it: risk management, checked data, technical file, logs, oversight, registration"));
                    duties.push(duty(2027, 12, 2, "Art. 26", "who uses it: a trained person in charge, logs for six months, tell the people concerned"));
                    Tier::HighRisk
                }
            },
            Kind::Product => {
                duties.push(duty(
                    2028,
                    8,
                    2,
                    "Art. 6(1), 9 to 15",
                    "assess it together with the product it belongs to",
                ));
                Tier::HighRisk
            }
        },
    };
    duties.sort_by_key(|d| d.from);
    Verdict { tier, duties }
}

const SYSTEM: &str = "You read a short description of a computer system and answer one question about it. \
Use only what the description says. Copy words exactly from the description.";

/// One question with fixed answers; the proof must stand in the text.
fn ask(
    llm: &dyn Llm,
    text: &str,
    question: &str,
    answers: &[&str],
) -> Result<Option<(String, String)>, Error> {
    let schema = json!({
        "type": "object",
        "properties": {
            "answer": {"type": "string", "enum": answers},
            "proof": {"type": "string", "maxLength": 90},
        },
        "required": ["answer", "proof"],
        "additionalProperties": false,
    });
    let user = format!(
        "Description:\n{text}\n\nQuestion: {question}\nFirst the answer, then the proof: a few words copied from the description."
    );
    let v: Value = match llm::ask_json(llm, SYSTEM, &user, &schema) {
        Ok(v) => v,
        Err(Error::Invalid(_)) => return Ok(None),
        Err(e) => return Err(e),
    };
    let get = |k: &str| v[k].as_str().unwrap_or_default().trim().to_string();
    Ok(Some((get("answer"), get("proof"))))
}

/// The words in the text that answer a question with yes.
fn quote(llm: &dyn Llm, text: &str, question: &str) -> Result<Option<String>, Error> {
    let schema = json!({
        "type": "object",
        "properties": {"words": {"type": "string", "maxLength": 90}},
        "required": ["words"],
        "additionalProperties": false,
    });
    let user = format!(
        "Description:\n{text}\n\nQuestion: {question}\nThe answer is yes. Copy the few words that show it."
    );
    match llm::ask_json(llm, SYSTEM, &user, &schema) {
        Ok(v) => Ok(v["words"]
            .as_str()
            .map(|w| w.trim().to_string())
            .filter(|w| contains_quote(text, w))),
        Err(Error::Invalid(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

const EU: [&str; 27] = [
    "Austria",
    "Belgium",
    "Bulgaria",
    "Croatia",
    "Cyprus",
    "Czechia",
    "Denmark",
    "Estonia",
    "Finland",
    "France",
    "Germany",
    "Greece",
    "Hungary",
    "Ireland",
    "Italy",
    "Latvia",
    "Lithuania",
    "Luxembourg",
    "Malta",
    "Netherlands",
    "Poland",
    "Portugal",
    "Romania",
    "Slovakia",
    "Slovenia",
    "Spain",
    "Sweden",
];

/// Whether a place named in the text lies in the Union. The model knows that Lyon is in France;
/// that France is a member stands in the list above.
fn place(llm: &dyn Llm, text: &str) -> Result<Option<(bool, String)>, Error> {
    if let Some(c) = EU.iter().find(|c| text.contains(*c)) {
        return Ok(Some((true, c.to_string())));
    }
    let string = |max: usize| json!({"type": "string", "maxLength": max});
    let user = format!(
        "Description:\n{text}\n\nWhich town, region or country is named in it? Only its name, or \"none\"."
    );
    let mut named = String::new();
    // Quickly first; with a reason only if that finds nothing.
    for fields in [vec!["place"], vec!["because", "place"]] {
        let properties: serde_json::Map<String, Value> = fields
            .iter()
            .map(|f| (f.to_string(), string(if *f == "place" { 40 } else { 90 })))
            .collect();
        let schema = json!({"type": "object", "properties": properties, "required": fields, "additionalProperties": false});
        let v = match llm::ask_json(llm, SYSTEM, &user, &schema) {
            Ok(v) => v,
            Err(Error::Invalid(_)) => continue,
            Err(e) => return Err(e),
        };
        let place = v["place"].as_str().unwrap_or_default().trim();
        if contains_quote(text, place) {
            named = place.into();
            break;
        }
    }
    if named.is_empty() {
        return Ok(None);
    }
    // The answer is free text: with a list of member states to choose from, the model put Texas in Spain.
    let schema = json!({
        "type": "object",
        "properties": {"country": string(40)},
        "required": ["country"],
        "additionalProperties": false,
    });
    let v = match llm::ask_json(
        llm,
        "You know geography.",
        &format!("In which country is {named}? Only the name of the country."),
        &schema,
    ) {
        Ok(v) => v,
        Err(Error::Invalid(_)) => return Ok(None),
        Err(e) => return Err(e),
    };
    let country = v["country"].as_str().unwrap_or_default().trim();
    let member = EU.iter().find(|c| country.contains(*c));
    let shown = if named.eq_ignore_ascii_case(country) {
        named.clone()
    } else {
        format!("{named} ({country})")
    };
    Ok((!country.is_empty()).then_some((member.is_some(), shown)))
}

/// A question with yes or no. The reason comes first: asked for the bare word, a small model says "no" too often,
/// even right after explaining why it is "yes".
fn check(llm: &dyn Llm, text: &str, question: &str) -> Result<Option<bool>, Error> {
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
        "Description:\n{text}\n\nQuestion: {question}\nFirst the reason in a few words, then whether the answer is yes."
    );
    match llm::ask_json(llm, SYSTEM, &user, &schema) {
        Ok(v) => Ok(v["yes"].as_bool()),
        Err(Error::Invalid(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn read(llm: &dyn Llm, text: &str) -> Result<Facts, Error> {
    let mut proof = Vec::new();
    let in_eu = place(llm, text)?.map(|(eu, p)| {
        proof.push(("place", p));
        eu
    });

    let list: String = USES
        .iter()
        .map(|u| format!("- {}: {}\n", u.id, u.means))
        .collect();
    let mut ids: Vec<&str> = USES.iter().map(|u| u.id).collect();
    ids.push("none");
    let first = ask(
        llm,
        text,
        &format!(
            "What is the system used for? Choose \"none\" unless one of these clearly fits:\n{list}- none: anything else"
        ),
        &ids,
    )?;
    let (mut use_id, mut no_use) = (None, false);
    if let Some((id, p)) = first {
        match find(&id) {
            // The choice is read again on its own.
            Some(u) => {
                if check(llm, text, u.question)? == Some(true) {
                    use_id = Some(u.id);
                    proof.push(("use", p));
                }
            }
            None => {
                let question = "Is the system used for decisions about jobs, schools, loans, insurance, public benefits, police, courts or borders, or to protect lives?";
                no_use = check(llm, text, question)? == Some(false);
            }
        }
    }
    let mut helper_only = Some(false);
    if use_id
        .and_then(find)
        .is_some_and(|u| u.kind == Kind::HighRisk)
    {
        let rates = check(
            llm,
            text,
            "Does the system itself give a rating, make a choice, sort, reject, control or warn?",
        )?;
        let reads = check(
            llm,
            text,
            "Does the description say that people look at every single case themselves?",
        )?;
        helper_only = match (rates, reads) {
            (Some(true), Some(false)) => Some(false),
            (Some(false), Some(true)) => Some(true),
            _ => None,
        };
    }
    let mut fact = |name: &'static str, question: &str| -> Result<bool, Error> {
        if check(llm, text, question)? != Some(true) {
            return Ok(false);
        }
        // A "yes" without words from the text is not a yes.
        let words = quote(llm, text, question)?;
        proof.extend(words.clone().map(|w| (name, w)));
        Ok(words.is_some())
    };
    let talks = fact(
        "talks",
        "Do people have a conversation with the system itself, by chat or by voice?",
    )?;
    let makes_media = fact(
        "makes",
        "Is there an artificial voice, picture, piece of music or video made by a computer?",
    )?;
    Ok(Facts {
        in_eu,
        use_id,
        no_use,
        helper_only,
        talks,
        makes_media,
        proof,
    })
}

/// What many people do instead: ask the model for the risk class.
pub fn model_alone(llm: &dyn Llm, text: &str) -> Result<Tier, Error> {
    let schema = json!({
        "type": "object",
        "properties": {
            // The reason first, as in the questions above: anything else would be unfair to the model.
            "because": {"type": "string", "maxLength": 240},
            "class": {"type": "string", "enum": ["prohibited", "high-risk", "high-risk use but exempt under Article 6(3)", "transparency duties only", "minimal risk", "outside the scope"]},
        },
        "required": ["because", "class"],
        "additionalProperties": false,
    });
    let v = llm::ask_json(
        llm,
        "You are an expert on the EU AI Act.",
        &format!(
            "Which class does this system fall into? First the reason in one or two sentences, then the class.\n\n{text}"
        ),
        &schema,
    )?;
    Ok(match v["class"].as_str().unwrap_or_default() {
        "prohibited" => Tier::Forbidden,
        "high-risk" => Tier::HighRisk,
        "transparency duties only" => Tier::Transparency,
        "minimal risk" => Tier::Minimal,
        "outside the scope" => Tier::Outside,
        _ => Tier::ExemptIfDocumented,
    })
}

pub struct Example {
    pub name: &'static str,
    pub text: &'static str,
    pub tier: Tier,
}

const fn e(name: &'static str, text: &'static str, tier: Tier) -> Example {
    Example { name, text, tier }
}

/// Invented systems. The questions were written with these at hand.
pub const EXAMPLES: [Example; 14] = [
    e(
        "CV ranking",
        "Our HR team in Lyon uploads the CVs we receive. The tool gives every applicant a score from 1 to 100 and hides those under 40 from the recruiters.",
        Tier::HighRisk,
    ),
    e(
        "Mood camera",
        "Cameras in our call centre in Lisbon watch the faces of the agents. When somebody looks angry or sad for more than a minute, the team leader gets a message.",
        Tier::Forbidden,
    ),
    e(
        "Shop assistant",
        "A chat window in our web shop answers questions about sizes and returns for customers in Germany and Austria.",
        Tier::Transparency,
    ),
    e(
        "Bread forecast",
        "Every night the model predicts how many loaves each of our bakeries in Copenhagen will sell the next day. The manager orders flour from it.",
        Tier::Minimal,
    ),
    e(
        "Loan desk",
        "Applicants for a consumer loan in Spain fill in a form. The model estimates how likely they are to pay it back, and the loan is approved or refused from that.",
        Tier::HighRisk,
    ),
    e(
        "Card fraud",
        "The system checks card payments in Italy as they happen and holds those that look like theft until the customer confirms them.",
        Tier::Minimal,
    ),
    e(
        "Exam camera",
        "During online exams at our university in Warsaw the software watches the webcam and marks students who may be cheating.",
        Tier::HighRisk,
    ),
    e(
        "Radio voice",
        "We make radio spots with a voice generated by a computer. It sounds like a well-known actor, who has agreed. The spots run in France.",
        Tier::Transparency,
    ),
    e(
        "CV typist",
        "The tool copies names, addresses and dates from CVs into our applicant database in Vienna. It rates nobody. Recruiters read every CV themselves.",
        Tier::ExemptIfDocumented,
    ),
    e(
        "Water network",
        "The model controls the pressure in the drinking water network of a town in Sweden and shuts valves by itself.",
        Tier::HighRisk,
    ),
    e(
        "Ambulance line",
        "Callers to the emergency number in Athens describe what happened. The system sorts the calls so that the most urgent ambulances leave first.",
        Tier::HighRisk,
    ),
    e(
        "Face search",
        "The company collects photos of faces from public websites and builds a database in which its customers in Belgium can look anybody up.",
        Tier::Forbidden,
    ),
    e(
        "Press guard",
        "A camera on our metal press recognises hands near the blade and stops the machine. We sell the presses in Germany.",
        Tier::HighRisk,
    ),
    e(
        "Warehouse jobs",
        "The tool ranks job applicants for warehouses in Texas. All applicants and all warehouses are in the United States.",
        Tier::Outside,
    ),
];

/// Written after the questions were finished, never used to change them.
pub const UNSEEN: [Example; 10] = [
    e(
        "Maths tutor",
        "Pupils in Helsinki type a maths question into a chat, and the program explains the way to the answer step by step. It gives no marks.",
        Tier::Transparency,
    ),
    e(
        "Life insurance",
        "People in the Netherlands who want a life insurance answer questions about their health. The model works out the price of the policy for each of them.",
        Tier::HighRisk,
    ),
    e(
        "Mole photo",
        "An app for patients in Belgium looks at a photo of a mole and says whether it may be skin cancer.",
        Tier::HighRisk,
    ),
    e(
        "Rubbish trucks",
        "The program plans the routes of the rubbish trucks in Bratislava from how full the bins are.",
        Tier::Minimal,
    ),
    e(
        "Shift planner",
        "The software of a supermarket chain in Poland gives every cashier shifts and tasks, depending on how fast they worked last month.",
        Tier::HighRisk,
    ),
    e(
        "Housing benefit",
        "A town in Portugal lets a model choose which families lose their housing benefit.",
        Tier::HighRisk,
    ),
    e(
        "Table booking",
        "Guests of our hotels in Croatia call a number and talk to a computer that books a table for them.",
        Tier::Transparency,
    ),
    e(
        "Loans in Toronto",
        "A bank in Toronto uses it to rate loan applications. All of its customers live in Canada.",
        Tier::Outside,
    ),
    e(
        "Meeting minutes",
        "It writes the minutes of our internal meetings in Dublin from the recording. An assistant corrects them before anybody reads them.",
        Tier::Minimal,
    ),
    e(
        "Witness rating",
        "A police force in Hungary uses the model to rate how reliable witnesses are.",
        Tier::HighRisk,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn facts(use_id: Option<&'static str>) -> Facts {
        Facts {
            in_eu: Some(true),
            use_id,
            no_use: use_id.is_none(),
            helper_only: Some(false),
            talks: false,
            makes_media: false,
            proof: vec![],
        }
    }

    fn yes(yes: bool) -> Value {
        json!({"because": "", "yes": yes})
    }

    fn a(answer: &str, proof: &str) -> Value {
        json!({"answer": answer, "proof": proof})
    }

    #[test]
    fn code_decides_the_class_and_the_dates() {
        let first = |f: &Facts| judge(f).duties.first().map(|d| d.from.to_string());
        assert_eq!(judge(&facts(Some("employment"))).tier, Tier::HighRisk);
        assert_eq!(
            first(&facts(Some("employment"))).as_deref(),
            Some("2027-12-02")
        );
        assert_eq!(
            first(&facts(Some("machine-safety"))).as_deref(),
            Some("2028-08-02")
        );
        assert_eq!(
            first(&facts(Some("feelings-at-work"))).as_deref(),
            Some("2025-02-02")
        );
        assert_eq!(
            first(&facts(Some("intimate-images"))).as_deref(),
            Some("2026-12-02")
        );
        assert_eq!(judge(&facts(None)).tier, Tier::Minimal);
        assert_eq!(
            judge(&Facts {
                talks: true,
                ..facts(None)
            })
            .tier,
            Tier::Transparency
        );
        // A chat that also ranks applicants has both kinds of duties.
        let both = judge(&Facts {
            talks: true,
            ..facts(Some("employment"))
        });
        assert_eq!((both.tier, both.duties.len()), (Tier::HighRisk, 3));
    }

    #[test]
    fn what_is_not_clear_goes_to_a_person() {
        assert_eq!(
            judge(&Facts {
                in_eu: None,
                ..facts(None)
            })
            .tier,
            Tier::AskAPerson
        );
        assert_eq!(
            judge(&Facts {
                no_use: false,
                ..facts(None)
            })
            .tier,
            Tier::AskAPerson
        );
        assert_eq!(
            judge(&Facts {
                helper_only: None,
                ..facts(Some("credit"))
            })
            .tier,
            Tier::AskAPerson
        );
    }

    #[test]
    fn two_readings_must_agree() {
        let text = EXAMPLES[4].text;
        // First "credit", then "no, it does not judge whether a person can pay back a loan".
        let llm = Scripted::new()
            .json(a("credit", "how likely they are to pay it back"))
            .json(yes(false))
            .json(yes(false))
            .json(yes(false));
        let f = read(&llm, text).unwrap();
        assert_eq!((f.use_id, judge(&f).tier), (None, Tier::AskAPerson));
    }

    #[test]
    fn a_place_the_text_does_not_name_does_not_count() {
        let llm = Scripted::new()
            .json(json!({"place": "Brussels"}))
            .json(json!({"because": "", "place": "Brussels"}))
            .json(a("none", ""))
            .json(yes(false))
            .json(yes(false))
            .json(yes(false));
        assert_eq!(read(&llm, EXAMPLES[3].text).unwrap().in_eu, None);
    }

    #[test]
    fn a_country_is_shown_once() {
        let shown = |place: &str, country: &str| {
            let llm = Scripted::new()
                .json(json!({"place": place}))
                .json(json!({"country": country}));
            super::place(&llm, "For our shops in Lyon and in Canada.").unwrap()
        };
        assert_eq!(shown("Canada", "Canada"), Some((false, "Canada".into())));
        assert_eq!(
            shown("Lyon", "France"),
            Some((true, "Lyon (France)".into()))
        );
    }

    #[test]
    fn the_model_is_never_told_about_risk_classes() {
        let llm = Scripted::new()
            .json(json!({"place": "none"}))
            .json(json!({"because": "", "place": "Lyon"}))
            .json(json!({"country": "France"}))
            .json(a("employment", "a score from 1 to 100"))
            .json(yes(true))
            .json(yes(true))
            .json(yes(false))
            .json(yes(false))
            .json(yes(false));
        let f = read(&llm, EXAMPLES[0].text).unwrap();
        assert_eq!(judge(&f).tier, Tier::HighRisk);
        let asked = format!("{:?}", llm.requests());
        assert!(
            !asked.contains("risk class")
                && !asked.contains("Annex")
                && !asked.contains("high-risk")
        );
    }
}
