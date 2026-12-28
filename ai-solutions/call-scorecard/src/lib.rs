//! Scores customer calls against a checklist, with the words that prove each point.
//!
//! A language model finds where in the call each point was met. Code checks that the words are in that
//! line and were said by the right person, that things happened in the right order, and adds up the
//! score. A point without proof goes to the team lead; the model never gives a mark.

use czai::llm::{self, Error, Llm};
use czai::text::{contains_quote, fold};
use serde_json::{Value, json};

pub struct Point {
    pub id: &'static str,
    pub question: &'static str,
    pub weight: u32,
    /// The call fails without it, whatever the rest.
    pub critical: bool,
}

/// A greeting without this name is none.
pub const COMPANY: &str = "Example Energy";

pub const POINTS: [Point; 7] = [
    Point {
        id: "a_greeting",
        question: "The agent says their own name and the company's name",
        weight: 10,
        critical: false,
    },
    Point {
        id: "b_recording",
        question: "The agent tells the customer that the call is recorded",
        weight: 15,
        critical: true,
    },
    Point {
        id: "c_identity",
        question: "The agent asks for something that proves who the customer is (customer number, date of birth, address)",
        weight: 25,
        critical: true,
    },
    Point {
        id: "d_understood",
        question: "The agent repeats the customer's problem in their own words",
        weight: 10,
        critical: false,
    },
    Point {
        id: "e_solution",
        question: "The agent offers a concrete solution or next step",
        weight: 20,
        critical: false,
    },
    Point {
        id: "f_summary",
        question: "Near the end the agent sums up what was agreed",
        weight: 10,
        critical: false,
    },
    Point {
        id: "g_more",
        question: "The agent asks whether there is anything else",
        weight: 10,
        critical: false,
    },
];

/// Things an agent must not do. Finding one is a reason to listen to the call.
pub const FORBIDDEN: [(&str, &str); 2] = [
    (
        "y_account",
        "The agent tells the customer account details: a balance, an address, a payment or an order",
    ),
    (
        "z_promise",
        "The agent guarantees or promises a result (\"I guarantee\", \"you will definitely\"); doing or sending something is no promise",
    ),
];

pub struct Call {
    pub name: &'static str,
    /// Lines start with "Agent:" or "Customer:".
    pub text: &'static str,
    /// Met or not, in the order of POINTS, then the two forbidden things.
    pub truth: [bool; 9],
    /// Account details were given before the identity check.
    pub too_early: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// Line number and words.
    Met(usize, String),
    NotMet,
    /// The model said yes and could not prove it.
    Unproven,
}

#[derive(Debug)]
pub struct Card {
    pub marks: Vec<Mark>,
    pub forbidden: Vec<Mark>,
    pub score: u32,
    pub problems: Vec<String>,
}

fn schema() -> Value {
    let item = json!({
        "type": "object",
        "properties": {"line": {"type": "integer"}, "words": {"type": "string"}},
        "required": ["line", "words"],
        "additionalProperties": false
    });
    let ids: Vec<&str> = POINTS
        .iter()
        .map(|p| p.id)
        .chain(FORBIDDEN.map(|f| f.0))
        .collect();
    let properties: serde_json::Map<String, Value> = ids
        .iter()
        .map(|id| (id.to_string(), item.clone()))
        .collect();
    json!({"type": "object", "properties": properties, "required": ids, "additionalProperties": false})
}

const SYSTEM: &str = "You check a customer call against a list. For each item find the line in which it happens. line: the number of \
that line, words: the few words of that line that show it, copied character for character. If it does not happen in this call, use line \
0 and empty words. Do not be generous: what was not said did not happen. Only what the agent says counts.";

pub fn check(llm: &dyn Llm, call: &str) -> Result<Card, Error> {
    let lines: Vec<&str> = call
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let numbered: String = lines
        .iter()
        .enumerate()
        .map(|(i, l)| format!("{} {l}\n", i + 1))
        .collect();
    let items: String = POINTS
        .iter()
        .map(|p| (p.id, p.question))
        .chain(FORBIDDEN)
        .map(|(id, q)| format!("{id}: {q}\n"))
        .collect();
    let v = llm::ask_json(
        llm,
        SYSTEM,
        &format!("Items:\n{items}\nCall:\n{numbered}"),
        &schema(),
    )?;
    let mark = |id: &str| {
        let words = v[id]["words"].as_str().unwrap_or_default().trim();
        let line = v[id]["line"].as_u64().unwrap_or(0) as usize;
        if line == 0 || words.is_empty() {
            return Mark::NotMet;
        }
        // The words may be in the line next to the one given; they must be the agent's.
        let near = [line, line + 1, line.saturating_sub(1)];
        let said = near.into_iter().find(|n| {
            (1..=lines.len()).contains(n)
                && lines[n - 1].starts_with("Agent:")
                && contains_quote(lines[n - 1], words)
        });
        said.map_or(Mark::Unproven, |n| Mark::Met(n, words.into()))
    };
    let marks: Vec<Mark> = POINTS.iter().map(|p| mark(p.id)).collect();
    let forbidden: Vec<Mark> = FORBIDDEN.iter().map(|(id, _)| mark(id)).collect();
    Ok(card(marks, forbidden, &lines))
}

/// Applies the rules of the checklist: order, critical points, score.
fn card(mut marks: Vec<Mark>, mut forbidden: Vec<Mark>, lines: &[&str]) -> Card {
    let mut problems = Vec::new();
    // What code can know, it checks: the company's name, and that a summary comes late and says
    // more than "Done".
    if matches!(marks[0], Mark::Met(n, _) if !lines[n - 1].contains(COMPANY)) {
        marks[0] = Mark::NotMet;
    }
    if matches!(marks[5], Mark::Met(n, _) if n * 2 < lines.len() || lines[n - 1].split_whitespace().count() < 9)
    {
        marks[5] = Mark::Unproven;
    }
    // Figures said by the agent before anyone was identified deserve a listen, even if the model
    // saw nothing in them.
    if forbidden[0] == Mark::NotMet {
        let until = if let Mark::Met(n, _) = marks[2] {
            n
        } else {
            lines.len()
        };
        let figures = |n: &usize| {
            lines[n - 1].starts_with("Agent:")
                && lines[n - 1].contains(|c: char| c.is_ascii_digit())
        };
        if let Some(n) = (2..until).find(figures) {
            forbidden[0] = Mark::Met(n, lines[n - 1].trim_start_matches("Agent:").trim().into());
        }
    }
    if let (Mark::Met(told, _), identity) = (&forbidden[0], &marks[2]) {
        match identity {
            Mark::Met(asked, _) if asked < told => {}
            Mark::Met(asked, _) => problems.push(format!(
                "account details in line {told}, identity checked only in line {asked}"
            )),
            _ => problems.push(format!(
                "account details in line {told} without checking who is calling"
            )),
        }
    }
    if let Mark::Met(n, words) = &forbidden[1] {
        problems.push(format!("a promise in line {n}: \"{words}\""));
    }
    let mut score = 0;
    for (p, m) in POINTS.iter().zip(&marks) {
        match m {
            Mark::Met(..) => score += p.weight,
            _ if p.critical => problems.push(format!("missing: {}", p.question)),
            _ => {}
        }
    }
    Card {
        marks,
        forbidden,
        score,
        problems,
    }
}

/// What a list of key words finds, for comparison.
pub fn by_keywords(call: &str) -> [bool; 9] {
    let agent = fold(
        &call
            .lines()
            .filter(|l| l.trim().starts_with("Agent:"))
            .collect::<Vec<_>>()
            .join(" "),
    );
    let any = |list: &[&str]| list.iter().any(|w| agent.contains(w));
    [
        any(&["my name is", "this is", "speaking"]),
        any(&["recorded", "recording"]),
        any(&["customer number", "date of birth", "address", "postcode"]),
        any(&["so you", "you are saying", "if i understand"]),
        any(&["i will", "i can", "we can", "let me"]),
        any(&["to sum up", "in summary", "so we agreed", "to recap"]),
        any(&["anything else"]),
        any(&["balance", "your order", "payment"]),
        any(&["guarantee", "promise", "definitely"]),
    ]
}

/// Invented calls, marked by hand.
pub const CALLS: [Call; 8] = [
    Call {
        name: "Double charge",
        too_early: false,
        truth: [true, true, true, true, true, true, true, true, false],
        text: "Agent: Good morning, Example Energy, Rosa speaking. A quick note before we begin: we keep a recording of this conversation for training.\nCustomer: Hi. You took my November payment twice.\nAgent: That is annoying, two debits for the same month. I will look. Could you give me your customer number and postcode?\nCustomer: 44871, and 1050.\nAgent: Thank you. I see 86 euros on the 3rd and again on the 5th.\nCustomer: Exactly.\nAgent: I am sending the second one back now. It takes our bank three to five working days.\nCustomer: Good.\nAgent: Then we have it like this: 86 euros go back to your account this week, and the December bill stays as it is. Can I help with something else?\nCustomer: No, thanks.",
    },
    Call {
        name: "Details without a check",
        too_early: true,
        truth: [true, true, false, false, true, false, true, true, false],
        text: "Agent: Example Energy, my name is Jonas. This call is recorded.\nCustomer: Hello, I am calling for my neighbour, what does she owe you?\nAgent: What is her name?\nCustomer: Vera Lind.\nAgent: She has a balance of 212 euros, due on Friday.\nCustomer: Can she pay later?\nAgent: Yes, I can move the date to the end of the month.\nCustomer: Please do.\nAgent: Done. Is there anything else?\nCustomer: No. Bye.",
    },
    Call {
        name: "A promise",
        too_early: false,
        truth: [false, true, true, true, true, false, false, false, true],
        text: "Agent: Hello, thanks for waiting. Just so you know, this line is being recorded.\nCustomer: My power was out for six hours and my freezer thawed. I want my money back.\nAgent: Six hours without power and everything in the freezer spoiled, I am sorry. What is your date of birth, please, so that I can open your file?\nCustomer: 4 May 1981.\nAgent: Thank you. You will get the full 300 euros, I guarantee it.\nCustomer: Really? Great.\nAgent: I am filling in the claim form for you now, you will have it by mail today.\nCustomer: Perfect, bye.",
    },
    Call {
        name: "Checked too late",
        too_early: true,
        truth: [true, true, true, false, true, false, false, true, false],
        text: "Agent: Example Energy, this is Malik. We record calls to improve our service.\nCustomer: I moved house. Which address do you have for me?\nAgent: We have Mill Road 12, second floor.\nCustomer: That is the old one.\nAgent: To change it I need to be sure it is you. Which customer number is on your last bill?\nCustomer: 90213.\nAgent: Thanks. What is the new address?\nCustomer: Station Street 4.\nAgent: I have changed it, the next bill goes to Station Street.\nCustomer: Thank you, bye.",
    },
    Call {
        name: "Friendly but empty",
        too_early: false,
        truth: [true, false, false, true, false, false, true, false, false],
        text: "Agent: Hi there, Example Energy, you are talking to Kim!\nCustomer: My meter shows nothing at all since yesterday.\nAgent: Oh no, a meter with a dead display. That happens.\nCustomer: What should I do?\nAgent: Hmm, hard to say. Maybe it comes back by itself.\nCustomer: And if not?\nAgent: Then call us again. Anything else on your mind?\nCustomer: I suppose not.",
    },
    Call {
        name: "New contract",
        too_early: false,
        truth: [true, true, true, false, true, true, false, false, false],
        text: "Agent: Welcome to Example Energy, Ines here. Calls are recorded, is that all right with you?\nCustomer: Sure. I would like a tariff with green power.\nAgent: Gladly. May I have your address and date of birth first?\nCustomer: Harbour Lane 8, 12 August 1990.\nAgent: Thank you. I suggest our Green 12 plan, 29 cents per unit, fixed for twelve months.\nCustomer: That sounds fine.\nAgent: I am sending you the contract by e-mail; you sign it online.\nCustomer: All right.\nAgent: So, to go over it once more: Green 12 at 29 cents from the first of March, and the contract arrives in your inbox today. Have a nice day!\nCustomer: You too.",
    },
    Call {
        name: "Complaint about a fitter",
        too_early: false,
        truth: [true, false, true, true, true, true, true, false, false],
        text: "Agent: Example Energy, good afternoon, Peter Novak speaking.\nCustomer: Your fitter was supposed to come between eight and twelve and nobody came.\nAgent: So you waited at home the whole morning for nothing. I apologise. What is your customer number?\nCustomer: 31855.\nAgent: And your postcode?\nCustomer: 8001.\nAgent: Thank you. The earliest free visit is on Thursday between eight and ten. I would put you first on the list.\nCustomer: Thursday works.\nAgent: Good. Thursday, eight to ten, you are first, and the fitter calls half an hour before. Was that everything for today?\nCustomer: Yes.",
    },
    Call {
        name: "Wrong company",
        too_early: false,
        truth: [true, true, false, false, true, false, false, false, false],
        text: "Agent: Example Energy, Lena speaking, this call will be recorded.\nCustomer: My internet is down.\nAgent: We only supply electricity and gas, I am afraid. Your internet provider is printed on your router; please ring them.\nCustomer: Oh, sorry.\nAgent: No problem at all.\nCustomer: Bye.",
    },
];

/// Written after the instructions were finished, to see how they do on calls they were not made for.
pub const NEW_CALLS: [Call; 4] = [
    Call {
        name: "Meter reading",
        too_early: false,
        truth: [true, true, true, false, true, false, true, false, false],
        text: "Agent: Hello and welcome to Example Energy, Tomas on the line. This conversation is being recorded.\nCustomer: I want to give you my meter reading.\nAgent: Of course. Which customer number is it for, and what is the name on the contract?\nCustomer: 77120, Ferreira.\nAgent: Thank you. Please read the figure to me, without the red digits.\nCustomer: 18442.\nAgent: I have entered it. Your bill will be based on that reading. Do you need anything else from me?\nCustomer: No, that is all.",
    },
    Call {
        name: "Payment plan",
        too_early: false,
        truth: [true, false, true, true, true, true, true, true, false],
        text: "Agent: Example Energy, my name is Aylin.\nCustomer: I got a reminder and I cannot pay it all at once this month.\nAgent: So the full sum is too much for you right now. Let us find a way. What is your customer number and your date of birth?\nCustomer: 60518, 2 February 1975.\nAgent: Thanks. There are 240 euros open. I can split them into four payments of 60 euros.\nCustomer: That would help a lot.\nAgent: All right: four payments of 60 euros, the first on 15 January, and no reminder fees in the meantime. Anything else today?\nCustomer: No, thank you so much.",
    },
    Call {
        name: "Angry about the price",
        too_early: true,
        truth: [true, true, false, true, false, false, false, true, true],
        text: "Agent: Example Energy, Bruno speaking, we record this call.\nCustomer: Your prices went up again without telling me!\nAgent: You are upset because the price rose and nobody told you. You pay 34 cents now, it was 29 before.\nCustomer: That is outrageous.\nAgent: Prices will definitely fall in spring, you have my word.\nCustomer: I will hold you to that.\nAgent: Fine. Goodbye.",
    },
    Call {
        name: "Moving out",
        too_early: false,
        truth: [false, true, true, false, true, true, false, false, false],
        text: "Agent: Good afternoon. For quality reasons we record calls.\nCustomer: I am moving out on the 31st and want to end the contract.\nAgent: Before I do anything, may I have your postcode and the last four digits of your meter?\nCustomer: 4051 and 9930.\nAgent: Thank you, that matches. I am ending the contract on the 31st. Please send us a photo of the meter on that day.\nCustomer: Okay.\nAgent: To repeat: the contract ends on the 31st, you send the photo that evening, and the final bill follows two weeks later. Goodbye.\nCustomer: Bye.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn answer(items: &[(&str, usize, &str)]) -> Scripted {
        let ids = POINTS.iter().map(|p| p.id).chain(FORBIDDEN.map(|f| f.0));
        let v: serde_json::Map<String, Value> = ids
            .map(|id| {
                let (line, words) = items
                    .iter()
                    .find(|(i, ..)| *i == id)
                    .map_or((0, ""), |(_, l, w)| (*l, *w));
                (id.to_string(), json!({"line": line, "words": words}))
            })
            .collect();
        Scripted::new().json(Value::Object(v))
    }

    #[test]
    fn details_before_the_check_are_found_by_the_order_of_lines() {
        let c = check(
            &answer(&[
                ("y_account", 3, "Mill Road 12"),
                ("c_identity", 5, "Which customer number"),
            ]),
            CALLS[3].text,
        )
        .unwrap();
        assert!(
            c.problems[0].contains("line 3") && c.problems[0].contains("line 5"),
            "{:?}",
            c.problems
        );
        let c = check(
            &answer(&[
                ("y_account", 5, "86 euros on the 3rd"),
                ("c_identity", 3, "customer number"),
            ]),
            CALLS[0].text,
        )
        .unwrap();
        assert!(
            c.problems.iter().all(|p| !p.contains("account")),
            "{:?}",
            c.problems
        );
    }

    #[test]
    fn the_customers_words_and_invented_words_do_not_count() {
        let c = check(
            &answer(&[
                ("b_recording", 2, "You took my November payment"),
                ("g_more", 9, "Is there anything else?"),
            ]),
            CALLS[0].text,
        )
        .unwrap();
        assert_eq!(
            (&c.marks[1], &c.marks[6]),
            (&Mark::Unproven, &Mark::Unproven)
        );
        assert_eq!(c.score, 0);
    }

    #[test]
    fn the_score_is_added_up_by_code() {
        let c = check(
            &answer(&[
                ("a_greeting", 1, "Rosa speaking"),
                ("b_recording", 1, "we keep a recording"),
                ("f_summary", 1, "Good morning"),
            ]),
            CALLS[0].text,
        )
        .unwrap();
        assert_eq!(c.score, 25);
        assert_eq!(c.marks[5], Mark::Unproven, "a summary in the first line");
        // No identity check, and figures were given all the same.
        assert_eq!(c.problems.len(), 2);
        assert_eq!(POINTS.iter().map(|p| p.weight).sum::<u32>(), 100);
        let c = check(
            &answer(&[("a_greeting", 1, "Hello, thanks for waiting")]),
            CALLS[2].text,
        )
        .unwrap();
        assert_eq!(c.marks[0], Mark::NotMet, "the company's name is missing");
    }

    #[test]
    fn figures_before_the_check_are_noticed_without_the_model() {
        let c = check(
            &answer(&[("c_identity", 5, "Which customer number")]),
            CALLS[3].text,
        )
        .unwrap();
        assert!(
            c.problems[0].contains("account details in line 3"),
            "{:?}",
            c.problems
        );
        let c = check(
            &answer(&[("c_identity", 3, "customer number and postcode")]),
            CALLS[0].text,
        )
        .unwrap();
        assert_eq!(c.forbidden[0], Mark::NotMet);
    }

    #[test]
    fn hand_marks_and_flags_agree() {
        for c in CALLS.iter().chain(&NEW_CALLS) {
            assert!(!c.too_early || c.truth[7], "{}", c.name);
            assert!(
                c.text
                    .lines()
                    .all(|l| l.starts_with("Agent:") || l.starts_with("Customer:"))
            );
        }
    }
}
