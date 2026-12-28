//! Fills in security and procurement questionnaires from answers people have already approved.
//!
//! Search finds the approved answers that could fit. A language model says which one, if any, really
//! answers the question. The text sent to the customer is the approved text, word for word: the model
//! cannot write an answer, so it cannot promise anything new. What nobody has answered yet goes to the
//! person who owns the subject.

use czai::date::Date;
use czai::llm::{self, Error, Llm};
use czai::search::Bm25;
use czai::text::words;
use serde_json::json;

pub struct Approved {
    pub id: &'static str,
    /// What this answer is about, in the words of earlier questions.
    pub question: &'static str,
    pub answer: &'static str,
    pub owner: &'static str,
    pub approved: &'static str,
}

/// Answers older than this many days need a fresh look before they are sent.
pub const VALID_FOR: i64 = 365;

/// The answers of an invented software company.
pub const LIBRARY: [Approved; 22] = [
    Approved {
        id: "enc-rest",
        question: "Is customer data encrypted at rest?",
        answer: "Yes. Databases and file storage are encrypted with AES-256.",
        owner: "Security",
        approved: "2026-08-03",
    },
    Approved {
        id: "enc-transit",
        question: "Is data encrypted in transit?",
        answer: "Yes. All connections use TLS 1.2 or higher; plain HTTP is redirected.",
        owner: "Security",
        approved: "2026-08-03",
    },
    Approved {
        id: "hosting",
        question: "Where is customer data hosted and stored? In which countries?",
        answer: "In the EU only: Frankfurt, with a second copy in Dublin.",
        owner: "Operations",
        approved: "2026-05-19",
    },
    Approved {
        id: "backup",
        question: "How often are backups made and how long are they kept?",
        answer: "Every night, kept for 35 days. A restore is tested every quarter.",
        owner: "Operations",
        approved: "2026-05-19",
    },
    Approved {
        id: "sso",
        question: "Do you support single sign-on, SAML or OpenID Connect?",
        answer: "Yes, SAML 2.0 and OpenID Connect, in the Business plan.",
        owner: "Product",
        approved: "2026-09-10",
    },
    Approved {
        id: "mfa",
        question: "Is multi-factor authentication enforced for your staff?",
        answer: "Yes, for every employee and every internal system, with hardware keys for administrators.",
        owner: "Security",
        approved: "2026-08-03",
    },
    Approved {
        id: "pentest",
        question: "How often do you run penetration tests, and by whom?",
        answer: "Once a year by an outside company. A summary is available under a confidentiality agreement.",
        owner: "Security",
        approved: "2026-08-03",
    },
    Approved {
        id: "breach",
        question: "How quickly do you notify customers of a data breach or security incident?",
        answer: "Within 48 hours after we confirm it, by e-mail to the contact named in the contract.",
        owner: "Legal",
        approved: "2026-06-22",
    },
    Approved {
        id: "subprocessors",
        question: "Which subprocessors or third parties process customer data?",
        answer: "The current list is on our website. Customers are told 30 days before a new one is added.",
        owner: "Legal",
        approved: "2026-06-22",
    },
    Approved {
        id: "dpa",
        question: "Do you sign a data processing agreement?",
        answer: "Yes. Our standard agreement follows Article 28 GDPR and includes the EU standard contractual clauses.",
        owner: "Legal",
        approved: "2026-06-22",
    },
    Approved {
        id: "deletion",
        question: "What happens to our data after the contract ends? When is it deleted?",
        answer: "You can export it for 30 days. After that it is deleted, and from backups within 35 more days.",
        owner: "Legal",
        approved: "2026-06-22",
    },
    Approved {
        id: "uptime",
        question: "What availability or uptime do you guarantee?",
        answer: "99.9% a month. Credits apply below that, as set out in the service agreement.",
        owner: "Operations",
        approved: "2026-05-19",
    },
    Approved {
        id: "support",
        question: "What are your support hours and response times?",
        answer: "Monday to Friday, 08:00 to 18:00 CET. Critical problems are answered within one hour, around the clock.",
        owner: "Support",
        approved: "2026-10-01",
    },
    Approved {
        id: "training",
        question: "Do employees receive security awareness training?",
        answer: "Yes, in their first week and every year after that, with phishing exercises.",
        owner: "People",
        approved: "2026-03-12",
    },
    Approved {
        id: "screening",
        question: "Are background checks done before hiring?",
        answer: "Yes, identity and references for everyone, and a criminal record check where the law allows it.",
        owner: "People",
        approved: "2026-03-12",
    },
    Approved {
        id: "logs",
        question: "Are access logs kept, and for how long?",
        answer: "Every access by our staff is logged. Logs are kept for 12 months and cannot be changed.",
        owner: "Security",
        approved: "2026-08-03",
    },
    Approved {
        id: "ai-training",
        question: "Is customer data used to train AI models?",
        answer: "No. Customer data is never used to train models, ours or anyone else's.",
        owner: "Legal",
        approved: "2026-06-22",
    },
    Approved {
        id: "dr",
        question: "What are your recovery time and recovery point objectives in a disaster?",
        answer: "Service is back within 4 hours, with at most 1 hour of data lost.",
        owner: "Operations",
        approved: "2026-05-19",
    },
    Approved {
        id: "vuln",
        question: "How fast are critical vulnerabilities patched?",
        answer: "Critical ones within 7 days, high ones within 30.",
        owner: "Security",
        approved: "2026-08-03",
    },
    Approved {
        id: "accessibility",
        question: "Does the product meet accessibility standards such as WCAG?",
        answer: "It meets WCAG 2.2 level AA except for the report designer, which is planned for next year.",
        owner: "Product",
        approved: "2025-04-02",
    },
    Approved {
        id: "api",
        question: "Do you offer an API?",
        answer: "Yes, a REST API with documentation and a sandbox, in every plan.",
        owner: "Product",
        approved: "2026-09-10",
    },
    Approved {
        id: "insurance",
        question: "Do you have liability and cyber insurance?",
        answer: "Yes, professional and cyber liability up to EUR 5 million per case.",
        owner: "Finance",
        approved: "2026-01-20",
    },
];

#[derive(Clone, Debug, PartialEq)]
pub enum Reply {
    /// The approved text of this entry.
    Send(&'static str),
    /// The right entry, but approved too long ago.
    Refresh(&'static str, &'static str),
    /// Nobody has approved an answer to this. The name is who should.
    Ask(&'static str),
}

pub fn entry(id: &str) -> Option<&'static Approved> {
    LIBRARY.iter().find(|a| a.id == id)
}

/// The entries most like the question, best first.
pub fn candidates(question: &str, k: usize) -> Vec<&'static Approved> {
    // The question counts twice: customers phrase theirs like earlier ones, not like our answers.
    let texts: Vec<String> = LIBRARY
        .iter()
        .map(|a| format!("{0} {0} {1}", a.question, a.answer))
        .collect();
    let mut found: Vec<&Approved> = Bm25::new(&texts)
        .search(question, k)
        .into_iter()
        .map(|(i, _)| &LIBRARY[i])
        .collect();
    // Too few words in common: fill up, so that the model sees some choice.
    for a in &LIBRARY {
        if found.len() < k && !found.iter().any(|f| f.id == a.id) {
            found.push(a);
        }
    }
    found
}

/// Who answers questions nobody has answered before.
pub fn owner(question: &str) -> &'static str {
    const TOPICS: [(&str, &[&str]); 6] = [
        (
            "Legal",
            &[
                "law",
                "gdpr",
                "contract",
                "liability",
                "privacy",
                "court",
                "legal",
                "ccpa",
                "hipaa",
                "personal",
            ],
        ),
        (
            "People",
            &[
                "employees",
                "staff",
                "employee",
                "diversity",
                "modern",
                "slavery",
                "hiring",
                "wage",
            ],
        ),
        (
            "Finance",
            &[
                "price",
                "invoice",
                "revenue",
                "financial",
                "bank",
                "payment",
                "accounts",
            ],
        ),
        (
            "Operations",
            &[
                "server",
                "backup",
                "data",
                "center",
                "centre",
                "monitoring",
                "carbon",
                "energy",
            ],
        ),
        (
            "Product",
            &[
                "feature",
                "roadmap",
                "integrate",
                "integration",
                "mobile",
                "language",
                "languages",
                "browser",
                "app",
            ],
        ),
        (
            "Security",
            &[
                "security",
                "iso",
                "soc",
                "certified",
                "audit",
                "keys",
                "firewall",
                "bug",
            ],
        ),
    ];
    let w = words(question);
    let hits = |list: &[&str]| w.iter().filter(|x| list.contains(&x.as_str())).count();
    TOPICS
        .iter()
        .rev()
        .max_by_key(|(_, list)| hits(list))
        .filter(|(_, list)| hits(list) > 0)
        .map_or("Sales", |(o, _)| o)
}

const SYSTEM: &str = "A customer sent a question about a software company. You see approved answers with their ids. Choose the id of \
the answer that settles exactly what is asked. Being about the same subject is not enough: if the customer asks for something the \
answer does not state (another standard, another number, another party, another kind of data), choose none. First write in asked \
what the customer wants to know, in a few words.";

const SEARCH: &str = "You help to search a library of approved answers about a software company: security, privacy, operations, \
support, product, staff. For the customer's question give 6 to 10 single search words: the technical terms such an answer or an \
earlier question would use, and synonyms. English only.";

/// Customers say "tell us if our information was leaked", the library says "breach". The model
/// supplies the usual terms; they are only used to search.
fn search_words(llm: &dyn Llm, question: &str) -> Result<String, Error> {
    let schema = json!({
        "type": "object",
        "properties": {"words": {"type": "array", "items": {"type": "string"}}},
        "required": ["words"],
        "additionalProperties": false
    });
    let v = llm::ask_json(llm, SEARCH, question, &schema)?;
    let list = v["words"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| w.as_str());
    Ok(list.take(12).collect::<Vec<_>>().join(" "))
}

pub fn answer(llm: &dyn Llm, question: &str, today: Date) -> Result<Reply, Error> {
    let found = candidates(&format!("{question} {}", search_words(llm, question)?), 6);
    let list: String = found
        .iter()
        .map(|a| format!("[{}] {}\n", a.id, a.answer))
        .collect();
    let mut ids: Vec<&str> = found.iter().map(|a| a.id).collect();
    ids.push("none");
    let schema = json!({
        "type": "object",
        "properties": {"asked": {"type": "string"}, "id": {"type": "string", "enum": ids}},
        "required": ["asked", "id"],
        "additionalProperties": false
    });
    let v = llm::ask_json(
        llm,
        SYSTEM,
        &format!("Approved answers:\n{list}\nQuestion: {question}"),
        &schema,
    )?;
    Ok(decide(v["id"].as_str().unwrap_or("none"), question, today))
}

fn decide(id: &str, question: &str, today: Date) -> Reply {
    let Some(a) = entry(id) else {
        return Reply::Ask(owner(question));
    };
    // Names of standards in the question must be in the answer: ISO 27001 is not SOC 2.
    let known = words(&format!("{} {}", a.question, a.answer));
    if words(question)
        .iter()
        .any(|w| STANDARDS.contains(&w.as_str()) && !known.contains(w))
    {
        return Reply::Ask(owner(question));
    }
    let approved = Date::parse(a.approved).expect("a date");
    if approved.until(today) > VALID_FOR {
        Reply::Refresh(a.id, a.owner)
    } else {
        Reply::Send(a.id)
    }
}

const STANDARDS: [&str; 10] = [
    "iso", "27001", "soc", "hipaa", "pci", "fedramp", "tisax", "ccpa", "c5", "508",
];

pub struct Asked {
    pub question: &'static str,
    /// The entry that answers it, or none.
    pub id: &'static str,
}

/// Questions as customers write them. A third has no approved answer, though many sound as if they had.
pub const QUESTIONS: [Asked; 30] = [
    Asked {
        question: "Describe how our records are protected on disk.",
        id: "enc-rest",
    },
    Asked {
        question: "Which encryption protects traffic between the browser and your servers?",
        id: "enc-transit",
    },
    Asked {
        question: "Will any of our data leave the European Union?",
        id: "hosting",
    },
    Asked {
        question: "For how many days can you go back to an earlier copy of the database?",
        id: "backup",
    },
    Asked {
        question: "Can our users log in with our own identity provider (Okta)?",
        id: "sso",
    },
    Asked {
        question: "Do your administrators need a second factor to sign in?",
        id: "mfa",
    },
    Asked {
        question: "When was the application last attacked by independent testers, and may we see the report?",
        id: "pentest",
    },
    Asked {
        question: "Within what time would we hear from you if our information was leaked?",
        id: "breach",
    },
    Asked {
        question: "List the suppliers who can see our data.",
        id: "subprocessors",
    },
    Asked {
        question: "Please confirm that you accept a contract under Article 28 GDPR.",
        id: "dpa",
    },
    Asked {
        question: "If we leave, how do we get our data back and when do you erase it?",
        id: "deletion",
    },
    Asked {
        question: "What is the monthly service level and what do we receive when you miss it?",
        id: "uptime",
    },
    Asked {
        question: "Can we reach somebody at night if the system is down?",
        id: "support",
    },
    Asked {
        question: "How do you teach your people to recognise phishing?",
        id: "training",
    },
    Asked {
        question: "Do you verify candidates before they join?",
        id: "screening",
    },
    Asked {
        question: "Can you show who of your staff opened our records last spring?",
        id: "logs",
    },
    Asked {
        question: "Do you or your suppliers use our content to improve machine learning models?",
        id: "ai-training",
    },
    Asked {
        question: "A data centre burns down. How long until we can work again and how much is lost?",
        id: "dr",
    },
    Asked {
        question: "What is your deadline for closing a critical security hole?",
        id: "vuln",
    },
    Asked {
        question: "Is the interface usable for blind employees with a screen reader?",
        id: "accessibility",
    },
    Asked {
        question: "Are you certified to ISO 27001?",
        id: "none",
    },
    Asked {
        question: "Please attach your latest SOC 2 Type II report.",
        id: "none",
    },
    Asked {
        question: "Can we hold the encryption keys ourselves?",
        id: "none",
    },
    Asked {
        question: "Can our data be stored in Singapore only?",
        id: "none",
    },
    Asked {
        question: "Do you run a public bug bounty programme?",
        id: "none",
    },
    Asked {
        question: "How much energy do your servers use, and is it renewable?",
        id: "none",
    },
    Asked {
        question: "Is multi-factor authentication available for our own users?",
        id: "none",
    },
    Asked {
        question: "Do you offer an app for Android phones?",
        id: "none",
    },
    Asked {
        question: "How many customers did you lose last year?",
        id: "none",
    },
    Asked {
        question: "Do you pay all employees at least a living wage?",
        id: "none",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    const TODAY: &str = "2026-12-28";

    fn ask(id: &str, question: &str) -> Reply {
        let llm = Scripted::new()
            .json(json!({"words": []}))
            .json(json!({"asked": "", "id": id}));
        answer(&llm, question, Date::parse(TODAY).unwrap()).unwrap()
    }

    #[test]
    fn only_approved_text_can_be_sent() {
        assert_eq!(
            ask("enc-rest", "Is customer data encrypted at rest?"),
            Reply::Send("enc-rest")
        );
        assert!(entry("enc-rest").unwrap().answer.contains("AES-256"));
        // An id that was not offered is refused by the schema before it gets here.
        let llm = Scripted::new()
            .json(json!({"words": []}))
            .json(json!({"asked": "", "id": "made-up"}));
        assert!(
            answer(
                &llm,
                "Is customer data encrypted at rest?",
                Date::parse(TODAY).unwrap()
            )
            .is_err()
        );
    }

    #[test]
    fn old_answers_are_not_sent() {
        assert_eq!(
            ask(
                "accessibility",
                "Does the product meet accessibility standards?"
            ),
            Reply::Refresh("accessibility", "Product")
        );
    }

    #[test]
    fn a_standard_nobody_mentioned_is_never_confirmed() {
        let q = "Do you run penetration tests under ISO 27001?";
        assert_eq!(ask("pentest", q), Reply::Ask("Security"));
        assert_eq!(
            ask("none", "Are we a good company for employees?"),
            Reply::Ask("People")
        );
        assert_eq!(ask("none", "Something else?"), Reply::Ask("Sales"));
    }

    #[test]
    fn every_sample_refers_to_an_entry_that_exists() {
        assert!(
            QUESTIONS
                .iter()
                .all(|q| q.id == "none" || entry(q.id).is_some())
        );
        assert!(LIBRARY.iter().all(|a| Date::parse(a.approved).is_some()));
        assert_eq!(candidates("zzz", 5).len(), 5);
    }

    #[test]
    fn search_words_bring_the_right_entry_forward() {
        let q = "Within what time would we hear from you if our information was leaked?";
        assert_ne!(candidates(q, 1)[0].id, "breach");
        assert_eq!(
            candidates(
                &format!("{q} data breach security incident notify notification"),
                1
            )[0]
            .id,
            "breach"
        );
    }
}
