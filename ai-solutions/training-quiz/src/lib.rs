//! Makes a quiz from a company document and throws out its own bad questions.
//!
//! A language model writes the questions. Then the program takes the test itself, twice: with the document,
//! where every question must have exactly the marked answer, and without it, where a question anybody can
//! guess shows itself. Only questions that pass both, and quote their proof, reach the colleagues.

use czai::llm::{self, Error, Llm};
use czai::ml::Rng;
use czai::text::{contains_quote, fold, numbers_in, similarity};
use serde_json::{Value, json};
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub section: usize,
    pub text: String,
    pub right: String,
    pub wrong: Vec<String>,
    /// Words from the document that prove the answer.
    pub proof: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fault {
    /// The proof is not in the document.
    NoProof,
    /// A number in the right answer is not in the proof.
    Number,
    /// The rule starts above or below the number, the answer names the number itself.
    Edge,
    /// Two options say the same, or one says nothing by itself.
    Options,
    /// A second option is right as well.
    TwoRight,
    /// The right answer is much longer than the others, or stands in the question.
    GivesItselfAway,
    /// With the document at hand, another option was chosen.
    Unclear,
    /// Without the document, the right one was found again and again.
    Guessable,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Fault::NoProof => "the quoted proof is not in the document",
            Fault::Number => "a number is not in the proof",
            Fault::Edge => "the rule says more or less than this number, the answer does not",
            Fault::Options => "the options are not four different answers",
            Fault::TwoRight => "another option is right as well",
            Fault::GivesItselfAway => "the right answer gives itself away",
            Fault::Unclear => "with the document at hand, another answer was chosen",
            Fault::Guessable => "anybody can answer it without the document",
        })
    }
}

/// Words that put a rule above or below a number.
const EDGE: [&str; 6] = ["than", "over", "above", "under", "below", "exceeds"];

fn words(s: &str) -> Vec<String> {
    let bare = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    fold(s).split_whitespace().map(bare).collect()
}

fn any(text: &[String], list: &[&str]) -> bool {
    text.iter().any(|w| list.contains(&w.as_str()))
}

/// The numbers behind "more than", "under" and the like.
fn edges(text: &[String]) -> Vec<f64> {
    text.windows(2)
        .filter(|w| any(&w[..1], &EDGE))
        .flat_map(|w| numbers_in(&w[1]))
        .collect()
}

/// "For more than 5 litres, call the shift leader": then "5 litres" is the wrong answer, although the number
/// is right. "Nobody stays longer than 25 minutes" is different: 25 minutes are allowed.
fn at_the_edge(q: &Question) -> bool {
    const LIMIT: [&str; 6] = ["most", "least", "maximum", "minimum", "limit", "longest"];
    const NO: [&str; 4] = ["nobody", "not", "never", "no"];
    let says_so = |s: &str| any(&words(s), &EDGE) || any(&words(s), &LIMIT);
    if says_so(&q.right) || says_so(&q.text) {
        return false;
    }
    let numbers = numbers_in(&q.right);
    let mut sentences = q.proof.split(". ").flat_map(|s| s.split("; ")).map(words);
    sentences.any(|s| !any(&s, &NO) && edges(&s).iter().any(|n| numbers.contains(n)))
}

/// If "more than 5 litres" is right, "10 litres" is right as well.
fn two_right(q: &Question) -> bool {
    const LESS: [&str; 8] = [
        "less", "fewer", "under", "below", "lower", "colder", "shorter", "earlier",
    ];
    let right = words(&q.right);
    let Some(&edge) = edges(&right).first() else {
        return false;
    };
    let less = any(&right, &LESS);
    q.wrong.iter().any(|option| {
        !any(&words(option), &EDGE)
            && numbers_in(option)
                .iter()
                .any(|n| if less { *n < edge } else { *n > edge })
    })
}

/// Faults that need no model.
pub fn faults(q: &Question, document: &str) -> Option<Fault> {
    if q.proof.split_whitespace().count() < 3 || !contains_quote(document, &q.proof) {
        return Some(Fault::NoProof);
    }
    let proven = numbers_in(&q.proof);
    if numbers_in(&q.right).iter().any(|n| !proven.contains(n)) {
        return Some(Fault::Number);
    }
    if at_the_edge(q) {
        return Some(Fault::Edge);
    }
    let all: Vec<&String> = q.wrong.iter().chain([&q.right]).collect();
    let same = |a: &str, b: &str| {
        fold(a) == fold(b)
            || (numbers_in(a) == numbers_in(b) && similarity(&fold(a), &fold(b)) > 0.92)
    };
    // The order is shuffled later: "all of the above" would lose its sense.
    let empty = |a: &str| matches!(a, "" | "A" | "B" | "C" | "D") || fold(a).contains("the above");
    if all.len() != 4
        || all.iter().any(|a| empty(a))
        || (0..4).any(|i| (0..i).any(|j| same(all[i], all[j])))
    {
        return Some(Fault::Options);
    }
    if two_right(q) {
        return Some(Fault::TwoRight);
    }
    let longest = q.wrong.iter().map(|w| w.chars().count()).max().unwrap_or(0);
    let right = q.right.chars().count();
    if (right > 25 && right * 10 > longest * 17)
        || (right > 3 && fold(&q.text).contains(&fold(&q.right)))
    {
        return Some(Fault::GivesItselfAway);
    }
    None
}

const SYSTEM: &str =
    "You prepare a short quiz for new colleagues about the rules of their company.";

pub fn write(
    llm: &dyn Llm,
    section: usize,
    text: &str,
    before: &[String],
) -> Result<Option<Question>, Error> {
    let string = |max: usize| json!({"type": "string", "maxLength": max});
    let schema = json!({
        "type": "object",
        "properties": {
            "a_question": string(160),
            "b_right_answer": string(90),
            "c_wrong_1": string(90),
            "d_wrong_2": string(90),
            "e_wrong_3": string(90),
            "f_proof": string(200),
        },
        "required": ["a_question", "b_right_answer", "c_wrong_1", "d_wrong_2", "e_wrong_3", "f_proof"],
        "additionalProperties": false,
    });
    let not: String = before.iter().map(|q| format!("- {q}\n")).collect();
    let avoid = if not.is_empty() {
        String::new()
    } else {
        format!("\nAlready asked, ask about something else:\n{not}")
    };
    let user = format!(
        "Part of the company rules:\n\"{text}\"\n\nWrite one question that only somebody who has read this can answer: a number, a place, a person, an order of steps, an exception. \
         One right answer and three wrong ones that sound just as likely, are about as long, and are clearly wrong according to the text. \
         As proof copy the sentence that holds the right answer.{avoid}"
    );
    let v: Value = match llm::ask_json(llm, SYSTEM, &user, &schema) {
        Ok(v) => v,
        Err(Error::Invalid(_)) => return Ok(None),
        Err(e) => return Err(e),
    };
    let get = |k: &str| v[k].as_str().unwrap_or_default().trim().to_string();
    let option = |k: &str| without_letter(&get(k)).to_string();
    Ok(Some(Question {
        section,
        text: get("a_question"),
        right: option("b_right_answer"),
        wrong: vec![
            option("c_wrong_1"),
            option("d_wrong_2"),
            option("e_wrong_3"),
        ],
        proof: get("f_proof"),
    }))
}

/// "B) Dry cardboard" becomes "Dry cardboard": the order of the options is ours, not the model's.
fn without_letter(s: &str) -> &str {
    let mut c = s.chars();
    match (c.next(), c.next()) {
        (Some('A'..='D'), Some(')' | '.' | ':')) => s[2..].trim_start(),
        _ => s,
    }
}

/// Takes the test like a colleague. `None` for the document: one who has not read it.
fn take(llm: &dyn Llm, q: &Question, document: Option<&str>, rng: &mut Rng) -> Result<bool, Error> {
    let mut options: Vec<&String> = q.wrong.iter().chain([&q.right]).collect();
    rng.shuffle(&mut options);
    let letters = ["A", "B", "C", "D"];
    let list: String = letters
        .iter()
        .zip(&options)
        .map(|(l, o)| format!("{l}) {o}\n"))
        .collect();
    let schema = json!({
        "type": "object",
        "properties": {
            "because": {"type": "string", "maxLength": 140},
            "letter": {"type": "string", "enum": letters},
        },
        "required": ["because", "letter"],
        "additionalProperties": false,
    });
    let (system, user) = match document {
        Some(d) => (
            "You answer questions about a text. Use only the text.",
            format!("Text:\n\"{d}\"\n\n{}\n{list}", q.text),
        ),
        None => (
            "You guess the answers of a quiz about a company you do not know. Use common sense.",
            format!("{}\n{list}", q.text),
        ),
    };
    match llm::ask_json(llm, system, &user, &schema) {
        Ok(v) => Ok(letters
            .iter()
            .position(|l| v["letter"] == *l)
            .is_some_and(|i| *options[i] == q.right)),
        Err(Error::Invalid(_)) => Ok(false),
        Err(e) => Err(e),
    }
}

/// All checks, the cheap ones first.
pub fn examine(
    llm: &dyn Llm,
    q: &Question,
    document: &str,
    rng: &mut Rng,
) -> Result<Option<Fault>, Error> {
    if let Some(f) = faults(q, document) {
        return Ok(Some(f));
    }
    if !take(llm, q, Some(document), rng)? {
        return Ok(Some(Fault::Unclear));
    }
    // By chance both tries hit in one of sixteen cases.
    if take(llm, q, None, rng)? && take(llm, q, None, rng)? {
        return Ok(Some(Fault::Guessable));
    }
    Ok(None)
}

/// Invented rules of an invented warehouse.
pub const DOCUMENT: [(&str, &str); 8] = [
    (
        "Access",
        "The gate on the north side opens at 5:40. Visitors get a yellow vest and are never alone in the hall. The badge must be worn on the left side; whoever forgets it gets a day badge at desk 3, twice a month at most.",
    ),
    (
        "Forklifts",
        "Forklifts drive at most 9 km/h, and 4 km/h in aisle 12, where people pick by hand. Before the first drive of the day the driver checks brakes, horn and fork, in this order, and signs the blue card. A forklift with a red tag is not moved, not even to make room.",
    ),
    (
        "Cold room",
        "Nobody stays in the cold room for longer than 25 minutes at a time. After that comes a break of 15 minutes in the warm room. The door has a handle inside; if it is stuck, pull the green cord next to the light switch.",
    ),
    (
        "Spills",
        "Small spills of oil are covered with granulate from the box at pillar C4. For more than 5 litres, call the shift leader before anything else and close the aisle on both sides. Granulate that has been used goes into the grey barrel, not into the waste.",
    ),
    (
        "Alarm",
        "At the alarm everybody leaves through the nearest exit and walks to the bus stop on Hafenstrasse, not to the car park. The shift leader counts the people with the list from the gate. Nobody goes back before the fire brigade has said so, even if the alarm stops.",
    ),
    (
        "Lifting",
        "Parcels over 18 kg are lifted by two people or with the vacuum lift. The vacuum lift is not used for wet cardboard. Heavy parcels go on the second shelf from the bottom, so that nobody has to bend or stretch.",
    ),
    (
        "Returns",
        "Returned goods wait in zone R for 48 hours before they are opened. Batteries that are bulging go straight into the sand box outside door 7. Each return gets a photo of all six sides before the parcel is cut.",
    ),
    (
        "Phones",
        "Phones stay in the locker, except for first aiders, who are marked with a white cross on the vest. Music over one earphone is allowed at the packing tables, but not in the aisles. Photos of the hall need the permission of the site manager in writing.",
    ),
];

/// Invented rules of an invented hotel, not used while building the program.
pub const UNSEEN: [(&str, &str); 8] = [
    (
        "Keys",
        "The spare key for every room hangs in the grey cabinet behind the reception, sorted by floor. Whoever takes one writes the time and the room into the green book and brings it back within 20 minutes. A guest without a key shows a passport, or names the date of arrival and the home address.",
    ),
    (
        "Rooms",
        "A room is cleaned from the window to the door, the bathroom last. Found things go to the reception in a bag with the room number and the date, and are kept for 90 days. Medicine that was left behind is not kept but taken to the pharmacy on Mill Street on Fridays.",
    ),
    (
        "Breakfast",
        "Breakfast is served from 6:45 to 10:15, on Sundays until 11:00. Hot dishes are measured every hour and thrown away if they are colder than 63 degrees. Guests with an allergy get the red folder with the recipes, not an answer from memory.",
    ),
    (
        "Complaints",
        "Whoever hears a complaint first keeps it until it is solved, even if another department has to do the work. Up to 50 euros may be given back without asking; above that the duty manager decides. No complaint is answered by text message.",
    ),
    (
        "Night",
        "After 23:00 the front door is locked and the night porter opens it. The porter walks round the house at 1:00 and at 4:00, starting in the cellar. If the bell rings during a round, the call goes to the phone on the porter's belt.",
    ),
    (
        "Pool",
        "The water of the pool is tested at 7:00 and at 15:00, and the result is written on the board next to the shower. Children under 12 swim only with an adult. In a thunderstorm the pool is closed until 30 minutes after the last thunder.",
    ),
    (
        "Laundry",
        "White towels are washed at 90 degrees, coloured ones at 60. Sheets with a hole go to the sewing room in the blue sack and are cut into cleaning cloths. The dryers are emptied of fluff after every second load.",
    ),
    (
        "Power cut",
        "In a power cut the lifts stop at the next floor and open. Two people walk up the stairs with lamps from the box under the bar and knock at every door. Candles are not lit. The generator feeds only the cold store and the emergency lights, for about 6 hours.",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn question() -> Question {
        Question {
            section: 1,
            text: "How fast may a forklift drive in aisle 12?".into(),
            right: "4 km/h".into(),
            wrong: vec!["9 km/h".into(), "6 km/h".into(), "12 km/h".into()],
            proof: "Forklifts drive at most 9 km/h, and 4 km/h in aisle 12".into(),
        }
    }

    fn letter(q: &Question, want: &str, rng: &mut Rng) -> Value {
        // The same shuffle as in `take`.
        let mut options: Vec<&String> = q.wrong.iter().chain([&q.right]).collect();
        rng.shuffle(&mut options);
        let letter = ["A", "B", "C", "D"][options.iter().position(|o| *o == want).unwrap()];
        json!({"because": "", "letter": letter})
    }

    #[test]
    fn options_bring_no_letters() {
        assert_eq!(
            ["B) Dry", "D. Wet", "A pallet", "DHL", "C"].map(without_letter),
            ["Dry", "Wet", "A pallet", "DHL", "C"]
        );
    }

    #[test]
    fn a_proof_has_to_be_in_the_document() {
        let text = DOCUMENT[1].1;
        assert_eq!(faults(&question(), text), None);
        let bad = |change: &dyn Fn(&mut Question)| {
            let mut q = question();
            change(&mut q);
            faults(&q, text)
        };
        assert_eq!(
            bad(&|q| q.proof = "Forklifts may race on Sundays".into()),
            Some(Fault::NoProof)
        );
        assert_eq!(bad(&|q| q.right = "5 km/h".into()), Some(Fault::Number));
        assert_eq!(bad(&|q| q.wrong[0] = "4 KM/H".into()), Some(Fault::Options));
        assert_eq!(bad(&|q| q.wrong[1] = "B".into()), Some(Fault::Options));
        assert_eq!(
            bad(&|q| q.wrong[2] = "None of the above".into()),
            Some(Fault::Options)
        );
        assert_eq!(
            bad(&|q| q.text = "May it drive 4 km/h in aisle 12?".into()),
            Some(Fault::GivesItselfAway)
        );
    }

    #[test]
    fn a_number_at_the_edge_of_a_rule_is_no_answer() {
        let fault = |section: usize, text: &str, right: &str, proof: &str| {
            let q = Question {
                section,
                text: text.into(),
                right: right.into(),
                wrong: ["1 of it", "2 of it", "3 of it"].map(String::from).to_vec(),
                proof: proof.into(),
            };
            faults(&q, DOCUMENT[section].1)
        };
        let oil = "For more than 5 litres, call the shift leader before anything else";
        let ask = "What amount of oil requires a call to the shift leader?";
        assert_eq!(fault(3, ask, "5 litres", oil), Some(Fault::Edge));
        assert_eq!(fault(3, ask, "more than 5 litres", oil), None);
        let ask = "From more than how many litres on is the shift leader called?";
        assert_eq!(fault(3, ask, "5 litres", oil), None);
        // A limit that must not be passed is an answer itself.
        let cold = "Nobody stays in the cold room for longer than 25 minutes at a time.";
        let ask = "How long may somebody stay in the cold room?";
        assert_eq!(fault(2, ask, "25 minutes", cold), None);
        let ask = "What is the least amount that needs the shift leader?";
        assert_eq!(fault(3, ask, "5 litres", oil), None);
        let lift = "Parcels over 18 kg are lifted by two people";
        let ask = "How heavy is a parcel that two people lift?";
        assert_eq!(fault(5, ask, "18 kg", lift), Some(Fault::Edge));
    }

    #[test]
    fn a_larger_number_is_right_as_well_when_more_than_is_asked() {
        let fault = |right: &str, wrong: [&str; 3], proof: &str, document: &str| {
            let q = Question {
                section: 0,
                text: "When is it done?".into(),
                right: right.into(),
                wrong: wrong.map(String::from).to_vec(),
                proof: proof.into(),
            };
            faults(&q, document)
        };
        let oil = "For more than 5 litres, call the shift leader before anything else";
        let more = |wrong| fault("more than 5 litres", wrong, oil, DOCUMENT[3].1);
        assert_eq!(
            more(["3 litres", "10 litres", "2 litres"]),
            Some(Fault::TwoRight)
        );
        assert_eq!(more(["3 litres", "more than 10 litres", "2 litres"]), None);
        let food = "Hot dishes are measured every hour and thrown away if they are colder than 63 degrees.";
        let colder = |wrong| fault("colder than 63 degrees", wrong, food, UNSEEN[2].1);
        assert_eq!(
            colder(["50 degrees", "70 degrees", "80 degrees"]),
            Some(Fault::TwoRight)
        );
        assert_eq!(colder(["65 degrees", "70 degrees", "80 degrees"]), None);
    }

    #[test]
    fn a_question_with_another_answer_in_the_document_is_dropped() {
        let q = question();
        let llm = Scripted::new().json(letter(&q, "9 km/h", &mut Rng::new(1)));
        assert_eq!(
            examine(&llm, &q, DOCUMENT[1].1, &mut Rng::new(1)).unwrap(),
            Some(Fault::Unclear)
        );
    }

    #[test]
    fn a_question_that_can_be_guessed_twice_is_dropped() {
        let q = question();
        let mut rng = Rng::new(2);
        let answers = [
            letter(&q, "4 km/h", &mut rng),
            letter(&q, "4 km/h", &mut rng),
            letter(&q, "4 km/h", &mut rng),
        ];
        let llm = answers.into_iter().fold(Scripted::new(), Scripted::json);
        assert_eq!(
            examine(&llm, &q, DOCUMENT[1].1, &mut Rng::new(2)).unwrap(),
            Some(Fault::Guessable)
        );
    }
}
