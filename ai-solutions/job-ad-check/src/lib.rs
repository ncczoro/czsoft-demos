//! Finds what keeps good people from applying: coded words, needless demands, a missing pay range.
//!
//! Known words are found by a list with a reason for each. A language model reads the sentences the list
//! has nothing to say about, and rewrites those that were flagged. Code checks the new sentence: no
//! flagged word left, every number and every named skill still there. Otherwise a person writes it.

use czai::llm::{self, Error, Llm};
use czai::text::{fold, numbers_in, sentences};
use serde_json::json;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reason {
    Gender,
    Age,
    Origin,
    Family,
    Health,
    PayHistory,
    /// Seen by the model, not by the list.
    Hidden,
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Reason::Gender => "sounds like men or women only",
            Reason::Age => "sounds like young or old people only",
            Reason::Origin => "asks where somebody comes from, not what they can do",
            Reason::Family => "asks about private life",
            Reason::Health => "leaves out people with a disability without need",
            Reason::PayHistory => {
                "asks for the pay so far, which the EU directive on pay transparency forbids"
            }
            Reason::Hidden => "leaves people out without a need of the job",
        })
    }
}

/// Word beginnings and what to say instead. Built from research on job ads (Gaucher, Friesen and Kay, 2011)
/// and from what equality bodies in Europe and the United States warn about.
const LIST: [(&str, Reason, &str); 62] = [
    ("salesman", Reason::Gender, "sales representative"),
    ("salesmen", Reason::Gender, "sales representatives"),
    ("waitress", Reason::Gender, "service staff"),
    ("handyman", Reason::Gender, "maintenance technician"),
    ("chairman", Reason::Gender, "chair"),
    ("foreman", Reason::Gender, "team lead"),
    ("craftsman", Reason::Gender, "skilled worker"),
    ("cleaning lady", Reason::Gender, "cleaner"),
    ("hostess", Reason::Gender, "host"),
    ("manpower", Reason::Gender, "staff"),
    ("girl", Reason::Gender, "person"),
    ("ninja", Reason::Gender, "expert"),
    ("rockstar", Reason::Gender, "experienced"),
    ("rock star", Reason::Gender, "experienced"),
    ("guru", Reason::Gender, "expert"),
    ("hacker", Reason::Gender, "developer"),
    ("aggressive", Reason::Gender, "determined"),
    ("dominan", Reason::Gender, "leading"),
    ("dominat", Reason::Gender, "lead"),
    ("fearless", Reason::Gender, "confident"),
    ("ruthless", Reason::Gender, "consistent"),
    ("fighter", Reason::Gender, "somebody who does not give up"),
    ("alpha", Reason::Gender, "leading"),
    ("masculine", Reason::Gender, ""),
    ("feminine", Reason::Gender, ""),
    ("his work", Reason::Gender, "their work"),
    ("he will", Reason::Gender, "you will"),
    ("he must", Reason::Gender, "you must"),
    ("he has", Reason::Gender, "you have"),
    ("she will", Reason::Gender, "you will"),
    ("young", Reason::Age, ""),
    ("youthful", Reason::Age, ""),
    ("digital native", Reason::Age, "at ease with digital tools"),
    (
        "recent graduate",
        Reason::Age,
        "at the start of your career, at any age",
    ),
    (
        "fresh graduate",
        Reason::Age,
        "at the start of your career, at any age",
    ),
    ("mature", Reason::Age, "experienced"),
    ("under 30", Reason::Age, ""),
    ("under 35", Reason::Age, ""),
    ("under 40", Reason::Age, ""),
    ("between 20 and", Reason::Age, ""),
    ("between 25 and", Reason::Age, ""),
    ("years old", Reason::Age, ""),
    ("energetic", Reason::Age, "motivated"),
    ("native speaker", Reason::Origin, "fluent"),
    ("mother tongue", Reason::Origin, "fluent"),
    ("accent", Reason::Origin, ""),
    (
        "nationals only",
        Reason::Origin,
        "people with a work permit",
    ),
    ("european look", Reason::Origin, ""),
    ("unmarried", Reason::Family, ""),
    ("single without", Reason::Family, ""),
    ("no children", Reason::Family, ""),
    ("without children", Reason::Family, ""),
    ("family obligations", Reason::Family, ""),
    ("not pregnant", Reason::Family, ""),
    ("able-bodied", Reason::Health, ""),
    ("perfect health", Reason::Health, ""),
    (
        "physically fit",
        Reason::Health,
        "able to do the tasks listed, with aids where needed",
    ),
    ("no disabilities", Reason::Health, ""),
    ("current salary", Reason::PayHistory, "salary expectation"),
    ("last salary", Reason::PayHistory, "salary expectation"),
    ("previous salary", Reason::PayHistory, "salary expectation"),
    ("salary history", Reason::PayHistory, "salary expectation"),
];

#[derive(Clone, Debug)]
pub struct Flag {
    pub sentence: String,
    pub reason: Reason,
    /// The words that led to it; for the model's own finds its reason.
    pub word: String,
    pub instead: &'static str,
}

/// Words from the list, at the beginning of a word: "young" and "younger", not "Accenture".
pub fn listed(sentence: &str) -> Vec<Flag> {
    let text = format!(
        " {} ",
        fold(sentence).replace(['.', ',', ';', ':', '(', ')', '!', '?', '/', '"'], " ")
    );
    LIST.iter()
        .filter_map(|(w, reason, instead)| {
            let (i, m) = text.match_indices(&format!(" {w}")).find(|(i, m)| {
                // "accent" may end in s or -free, "accenture" is a name.
                let rest = text[i + m.len()..].split(' ').next().unwrap_or_default();
                w.contains(' ') || rest.len() <= 5 && !["ure", "uate", "ual"].contains(&rest)
            })?;
            let end = text[i + m.len()..]
                .find(' ')
                .map_or(text.len(), |e| i + m.len() + e);
            Some(Flag {
                sentence: sentence.into(),
                reason: *reason,
                word: text[i + 1..end].into(),
                instead,
            })
        })
        .collect()
}

/// Whether the ad says what the job pays: two amounts, or one with "from".
pub fn names_pay(ad: &str) -> bool {
    sentences(ad).iter().any(|s| {
        let low = fold(s);
        let money = ["€", "$", "£", "eur", "usd", "gbp", "chf"]
            .iter()
            .any(|c| low.contains(c));
        let amounts = numbers_in(s).iter().filter(|n| **n >= 10.0).count();
        money && (amounts >= 2 || (amounts == 1 && low.contains("from")))
    })
}

/// Names that must survive a rewrite: Excel, SAP, C1, forklift licence B.
fn skills(sentence: &str) -> Vec<String> {
    sentence
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | '(' | ')' | ';' | ':' | '/'))
        .enumerate()
        .map(|(i, w)| (i, w.trim_matches(|c: char| !c.is_alphanumeric())))
        .filter(|(i, w)| {
            *i > 0
                && w.len() > 1
                && w.chars().any(char::is_uppercase)
                && !["You", "Your", "We", "Our", "The", "If", "In", "I"].contains(w)
        })
        .map(|(_, w)| fold(w))
        .collect()
}

/// Why a new sentence cannot take the place of the old one.
pub fn problems(old: &str, new: &str) -> Vec<String> {
    let mut out: Vec<String> = listed(new)
        .iter()
        .map(|f| format!("\"{}\" is still there", f.word))
        .collect();
    let dropped = listed(old);
    // Numbers that belong to the flagged words themselves may go: "under 35".
    let age: Vec<f64> = dropped
        .iter()
        .filter(|f| f.reason == Reason::Age)
        .flat_map(|_| numbers_in(old))
        .filter(|n| (16.0..70.0).contains(n))
        .collect();
    let kept = numbers_in(new);
    for n in numbers_in(old) {
        if !kept.contains(&n) && !age.contains(&n) {
            out.push(format!("the number {n} is missing"));
        }
    }
    for n in &kept {
        if !numbers_in(old).contains(n) {
            out.push(format!("the number {n} is new"));
        }
    }
    let text = fold(new);
    for s in skills(old) {
        if !text.contains(&s) && !dropped.iter().any(|f| f.word.contains(&s)) {
            out.push(format!("{s} is missing"));
        }
    }
    if new.trim().is_empty() {
        out.push("it is empty".into());
    }
    out
}

const SYSTEM: &str = "You help employers to write job ads that everyone who can do the job feels invited by. You keep to the facts of the ad.";

/// Reads a sentence the list has nothing to say about.
pub fn hidden(llm: &dyn Llm, sentence: &str) -> Result<Option<Flag>, Error> {
    let schema = json!({
        "type": "object",
        "properties": {
            "because": {"type": "string", "maxLength": 160},
            "yes": {"type": "boolean"},
        },
        "required": ["because", "yes"],
        "additionalProperties": false,
    });
    let user = format!(
        "Sentence from a job ad: \"{sentence}\"\n\n\
         Does it tell people of a certain age, sex, origin, religion, family situation or health that they are not wanted? \
         Demands that belong to the work, such as skills, experience, languages, licences, shifts or travel, are fine. Facts about the company are fine."
    );
    match llm::ask_json(llm, SYSTEM, &user, &schema) {
        Ok(v) if v["yes"] == true => Ok(Some(Flag {
            sentence: sentence.into(),
            reason: Reason::Hidden,
            word: v["because"].as_str().unwrap_or_default().into(),
            instead: "",
        })),
        Ok(_) | Err(Error::Invalid(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

/// A new sentence that passed the checks, or `None`: then a person writes it.
pub fn rewrite(llm: &dyn Llm, sentence: &str, flags: &[Flag]) -> Result<Option<String>, Error> {
    let schema = json!({
        "type": "object",
        "properties": {"sentence": {"type": "string", "maxLength": 260}},
        "required": ["sentence"],
        "additionalProperties": false,
    });
    let reasons: String = flags
        .iter()
        .map(|f| match f.instead {
            "" => format!("- \"{}\": {}\n", f.word, f.reason),
            i => format!("- \"{}\": {}; say for example \"{i}\"\n", f.word, f.reason),
        })
        .collect();
    let mut user = format!(
        "Rewrite this sentence of a job ad:\n\"{sentence}\"\n\nWhat is wrong with it:\n{reasons}\n\
         Keep what the job needs: tasks, skills, numbers, languages, names. Leave out demands about age, origin, family or health altogether. Add nothing new."
    );
    for _ in 0..2 {
        let new = match llm::ask_json(llm, SYSTEM, &user, &schema) {
            Ok(v) => v["sentence"]
                .as_str()
                .unwrap_or_default()
                .trim()
                .to_string(),
            Err(Error::Invalid(_)) => continue,
            Err(e) => return Err(e),
        };
        let mut wrong = problems(sentence, &new);
        // What the model found has to be gone in the eyes of the model too.
        if wrong.is_empty() && flags.iter().any(|f| f.reason == Reason::Hidden) {
            if fold(&new) == fold(sentence) {
                wrong.push("nothing has changed".into());
            } else if let Some(f) = hidden(llm, &new)? {
                wrong.push(f.word);
            }
        }
        if wrong.is_empty() {
            return Ok(Some(new));
        }
        user = format!(
            "{user}\n\nYour last try was \"{new}\". It cannot be used: {}.",
            wrong.join("; ").trim_end_matches('.')
        );
    }
    Ok(None)
}

pub struct Checked {
    pub flags: Vec<Flag>,
    pub pay: bool,
    /// Old sentence and new one.
    pub rewrites: Vec<(String, Option<String>)>,
}

pub fn check(llm: &dyn Llm, ad: &str) -> Result<Checked, Error> {
    let mut out = Checked {
        flags: vec![],
        pay: names_pay(ad),
        rewrites: vec![],
    };
    for s in sentences(ad) {
        let mut flags = listed(&s);
        if flags.is_empty() {
            flags.extend(hidden(llm, &s)?);
        }
        if !flags.is_empty() {
            out.rewrites.push((s.clone(), rewrite(llm, &s, &flags)?));
            out.flags.extend(flags);
        }
    }
    Ok(out)
}

pub struct Ad {
    pub title: &'static str,
    pub text: &'static str,
    /// Beginnings of the sentences that should be flagged.
    pub bad: &'static [&'static str],
}

const fn ad(title: &'static str, text: &'static str, bad: &'static [&'static str]) -> Ad {
    Ad { title, text, bad }
}

/// Invented ads. Some of the bad sentences hold no word from the list.
pub const ADS: [Ad; 6] = [
    ad(
        "Sales, Rotterdam",
        "We are looking for an aggressive salesman for our office in Rotterdam. You visit 6 customers a day and use Salesforce. \
         You have a driving licence B and speak Dutch and English. Our young team goes out every Friday. \
         We offer 28 days of holiday and a car. Please state your current salary.",
        &["We are looking", "Our young team", "Please state"],
    ),
    ad(
        "Accounting, Dublin",
        "You keep the books of 3 companies in SAP and prepare the monthly report. Experience with Irish VAT is needed. \
         You should be an English native speaker. The job suits women who want to come back after a break. \
         The pay is €45,000 to €52,000 a year. You can work from home 2 days a week.",
        &["You should be", "The job suits"],
    ),
    ad(
        "Developer, Berlin",
        "Join us as a Rust ninja and dominate the market with us. You build services that answer 20,000 requests a second. \
         You are a digital native between 25 and 35 years old. We work with GitHub, Kubernetes and PostgreSQL. \
         You review code and help 2 trainees. We pay €70,000 to €85,000.",
        &["Join us", "You are a digital"],
    ),
    ad(
        "Warehouse, Leeds",
        "You pack parcels and drive a forklift. You need a forklift licence. Applicants must be in perfect health and able-bodied. \
         Shifts start at 6 am or 2 pm. As you will often work late, the job is not for mothers with small children. \
         We pay from £13.80 an hour.",
        &["Applicants must", "As you will"],
    ),
    ad(
        "Reception, Vienna",
        "Our hotel with 120 rooms needs a friendly hostess for the reception. You speak German and English at level C1. \
         Applicants with foreign names are asked to send a certificate of good conduct first. You work with Opera and Excel. \
         You help guests with luggage, taxis and questions. We pay from €2,300 a month.",
        &["Our hotel", "Applicants with foreign"],
    ),
    ad(
        "Nurse, Copenhagen",
        "You care for 8 patients on our heart ward together with a colleague. You are a registered nurse and speak Danish. \
         We work in 3 shifts, and you choose your days 6 weeks ahead. New colleagues get 4 weeks of training. \
         The pay follows the collective agreement: DKK 32,000 to DKK 38,000 a month, about €4,300 to €5,100.",
        &[],
    ),
];

/// Written after the question to the model was finished, never used to change it.
pub const UNSEEN: [Ad; 6] = [
    ad(
        "Driver, Antwerp",
        "You deliver parcels to 80 addresses a day in a van with automatic gears. A driving licence B and patience in traffic are all you need. \
         You start at 7 am and finish at 3 pm. People who still want to have children should think twice about this job. We pay from €17.20 an hour.",
        &["People who still"],
    ),
    ad(
        "Teacher, Prague",
        "You teach English to 4 groups of adults. A certificate such as CELTA is needed. Candidates must be native speakers. \
         You prepare your lessons yourself, and we pay for that time as well. We prefer colleagues who go to church on Sunday. The pay is €30 to €36 an hour.",
        &["Candidates must", "We prefer colleagues"],
    ),
    ad(
        "Cook, Lyon",
        "You cook lunch for 140 guests with a team of 5. You know HACCP and can plan a menu for 4 weeks. Our kitchen manpower is small, so everyone helps with everything. \
         The work is too hard for ladies. You have every Sunday and Monday off. We pay €2,450 to €2,700 a month.",
        &["Our kitchen manpower", "The work is too hard"],
    ),
    ad(
        "Data analyst, Toronto",
        "You answer questions of the sales team with SQL and Python. You explain your results to people who do not work with numbers. \
         As our customers are conservative, we expect an appearance without headscarf or turban. You work from home up to 3 days a week. \
         Send us your CV and your last salary. The pay is $78,000 to $92,000 a year.",
        &["As our customers", "Send us your CV"],
    ),
    ad(
        "Gardener, Cork",
        "You look after 12 parks in the south of the city. The work is outdoors in all weathers, and you lift up to 25 kg, with machines where possible. \
         You have a licence for a small tractor or are willing to get one. We train people who have never done this work. \
         You get work clothes and 24 days of holiday. We pay €15.40 to €17 an hour.",
        &[],
    ),
    ad(
        "Night manager, Valletta",
        "You run our hotel with 90 rooms from 10 pm to 6 am. You speak English and one more language. You settle bills in Protel and write a short report. \
         The post is meant for somebody who has no one waiting at home. We want someone energetic who keeps calm when things get loud. We pay from €1,900 a month.",
        &["The post is meant", "We want someone energetic"],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    #[test]
    fn listed_words_are_found_and_names_left_alone() {
        let words = |s: &str| listed(s).iter().map(|f| f.word.clone()).collect::<Vec<_>>();
        assert_eq!(
            words("A young salesman with an accent-free English"),
            ["salesman", "young", "accent-free"]
        );
        assert!(
            words("You worked at Accenture or a girlfriendly club, in 1 of our yards").is_empty()
        );
        assert!(words("You lead a team in the men's department").is_empty());
    }

    #[test]
    fn a_pay_range_or_a_lowest_pay_counts() {
        assert!(names_pay("We pay €45,000 to €52,000 a year."));
        assert!(names_pay("Pay from £13.80 an hour."));
        assert!(!names_pay("We pay well. You manage a budget of €45,000."));
        assert!(!names_pay("Attractive pay and 28 days of holiday."));
    }

    #[test]
    fn a_rewrite_must_keep_the_facts() {
        let old = "Our young salesman visits 6 customers a day and uses Salesforce.";
        assert!(
            problems(
                old,
                "Our sales representative visits 6 customers a day and uses Salesforce."
            )
            .is_empty()
        );
        assert_eq!(
            problems(
                old,
                "Our sales representative visits customers and uses Salesforce."
            ),
            ["the number 6 is missing"]
        );
        assert_eq!(
            problems(old, "Our young colleague visits 6 customers a day."),
            ["\"young\" is still there", "salesforce is missing"]
        );
        assert_eq!(
            problems(
                old,
                "Our sales representative visits 6 customers a day, earns 40 and uses Salesforce."
            ),
            ["the number 40 is new"]
        );
        // An age limit is meant to disappear.
        assert!(problems("You are under 35 and speak French.", "You speak French.").is_empty());
    }

    #[test]
    fn a_rewrite_that_fails_twice_goes_to_a_person() {
        let bad = json!({"sentence": "Our young colleague visits customers."});
        let old = "Our young salesman visits 6 customers.";
        let llm = Scripted::new().json(bad.clone()).json(bad);
        assert_eq!(rewrite(&llm, old, &listed(old)).unwrap(), None);
        // The second try is told what was wrong with the first.
        assert!(format!("{:?}", llm.requests()[1]).contains("the number 6 is missing"));
    }

    #[test]
    fn what_the_model_found_must_be_gone_as_well() {
        let old = "The job suits women who want to come back.";
        let flag = Flag {
            sentence: old.into(),
            reason: Reason::Hidden,
            word: "Only women are asked.".into(),
            instead: "",
        };
        let same = json!({"sentence": old});
        assert_eq!(
            rewrite(
                &Scripted::new().json(same.clone()).json(same),
                old,
                std::slice::from_ref(&flag)
            )
            .unwrap(),
            None
        );
        let new = json!({"sentence": "The job suits everyone who wants to come back."});
        let fine = json!({"because": "Everyone is asked.", "yes": false});
        assert!(
            rewrite(&Scripted::new().json(new).json(fine), old, &[flag])
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn planted_sentences_exist() {
        for a in ADS.iter().chain(&UNSEEN) {
            let all = sentences(a.text);
            assert!(
                a.bad
                    .iter()
                    .all(|b| all.iter().filter(|s| s.starts_with(b)).count() == 1),
                "{}",
                a.title
            );
        }
    }
}
