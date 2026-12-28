//! Invented events with values just below, on and just above each limit, and requests with what should happen.

use crate::{Action, Event};

pub fn events() -> Vec<Event> {
    let mut out = Vec::new();
    let s = |x: f64| x.to_string();
    for (i, total) in [9.5, 10.0, 120.0, 500.0, 500.01, 999.0, 1_000.0, 1_500.0]
        .into_iter()
        .enumerate()
    {
        for (j, country) in ["Norway", "Denmark", "Germany"].into_iter().enumerate() {
            for (first, items) in [("yes", 1.0), ("no", 20.0), ("no", 21.0)] {
                let order = 1_000 + out.len();
                out.push(Event {
                    name: "order_paid",
                    fields: vec![
                        ("order", order.to_string()),
                        (
                            "customer",
                            ["Nora Lind", "Emil Krag", "Sara Vogt"][(i + j) % 3].into(),
                        ),
                        ("email", format!("buyer{order}@mail.example")),
                        ("total", s(total)),
                        ("country", country.into()),
                        ("items", s(items)),
                        ("first_order", first.into()),
                    ],
                });
            }
        }
    }
    for topic in ["partnership", "repair", "press", "delivery"] {
        for message in [
            "I have a question about your bicycles.",
            "I would like a refund for the lights.",
        ] {
            out.push(Event {
                name: "form_sent",
                fields: vec![
                    ("name", "Ivo Marek".into()),
                    ("email", "ivo@mail.example".into()),
                    ("topic", topic.into()),
                    ("message", message.into()),
                ],
            });
        }
    }
    for total in [40.0, 50.0, 900.0, 2_000.0, 2_400.0] {
        for days in [1.0, 14.0, 15.0, 29.0, 30.0, 45.0] {
            out.push(Event {
                name: "invoice_overdue",
                fields: vec![
                    ("invoice", (700 + out.len()).to_string()),
                    ("customer", "Velo Nord".into()),
                    ("email", "office@velonord.example".into()),
                    ("total", s(total)),
                    ("days_late", s(days)),
                ],
            });
        }
    }
    for left in [0.0, 2.0, 3.0, 4.0, 5.0, 9.0] {
        out.push(Event {
            name: "stock_low",
            fields: vec![
                ("product", "Bell".into()),
                ("left", s(left)),
                ("supplier", "Klang".into()),
            ],
        });
    }
    for stars in [1.0, 2.0, 3.0, 4.0, 5.0] {
        for text in ["It does what it should.", "Arrived broken, sadly."] {
            out.push(Event {
                name: "review_posted",
                fields: vec![
                    ("product", "Helmet".into()),
                    ("stars", s(stars)),
                    ("text", text.into()),
                    ("customer", "Ada Rossi".into()),
                    ("email", "ada@mail.example".into()),
                ],
            });
        }
    }
    out
}

pub struct Sample {
    pub text: &'static str,
    pub when: fn(&Event) -> bool,
    /// Kind of action and receiver; "{email}" is the person in the event.
    pub does: &'static [(&'static str, &'static str)],
}

impl Sample {
    /// Whether an automation does the right thing for an event: same actions, same receivers.
    pub fn right(&self, e: &Event, done: &[Action]) -> bool {
        let mut want: Vec<(String, String)> = if (self.when)(e) {
            self.does
                .iter()
                .map(|(k, to)| {
                    (
                        k.to_string(),
                        to.replace("{email}", e.get("email")).to_lowercase(),
                    )
                })
                .collect()
        } else {
            vec![]
        };
        let mut have: Vec<(String, String)> = done
            .iter()
            .map(|a| (a.kind.clone(), a.to.to_lowercase()))
            .collect();
        want.sort();
        have.sort();
        want == have
    }
}

const fn s(
    text: &'static str,
    when: fn(&Event) -> bool,
    does: &'static [(&'static str, &'static str)],
) -> Sample {
    Sample { text, when, does }
}

/// Used while the form and the checks were written.
pub const REQUESTS: [Sample; 20] = [
    s(
        "When an order above 500 euros is paid, post it in #vip and create a task for Mia to call the customer.",
        |e| e.name == "order_paid" && e.number("total") > 500.0,
        &[("chat", "#vip"), ("task", "Mia")],
    ),
    s(
        "Every time a review with 2 stars or less comes in, tell #support.",
        |e| e.name == "review_posted" && e.number("stars") <= 2.0,
        &[("chat", "#support")],
    ),
    s(
        "If an invoice is more than 14 days late, send the customer a friendly reminder and give Omar a task.",
        |e| e.name == "invoice_overdue" && e.number("days_late") > 14.0,
        &[("email", "{email}"), ("task", "Omar")],
    ),
    s(
        "Contact form with the topic 'partnership': please forward it to lena@fjord.example.",
        |e| e.name == "form_sent" && e.get("topic") == "partnership",
        &[("email", "lena@fjord.example")],
    ),
    s(
        "When fewer than 5 pieces are left, Jonas should get a task to order more from the supplier.",
        |e| e.name == "stock_low" && e.number("left") < 5.0,
        &[("task", "Jonas")],
    ),
    s(
        "Send a welcome e-mail to everyone who orders for the first time.",
        |e| e.name == "order_paid" && e.get("first_order") == "yes",
        &[("email", "{email}")],
    ),
    s(
        "Orders to Norway worth at least 1,000 euros need customs papers: task for Omar.",
        |e| e.name == "order_paid" && e.get("country") == "Norway" && e.number("total") >= 1_000.0,
        &[("task", "Omar")],
    ),
    s(
        "Thank everyone by e-mail who gives us 5 stars.",
        |e| e.name == "review_posted" && e.number("stars") == 5.0,
        &[("email", "{email}")],
    ),
    s(
        "When somebody writes 'refund' in the contact form, tell #support and make a task for Mia.",
        |e| e.name == "form_sent" && e.get("message").contains("refund"),
        &[("chat", "#support"), ("task", "Mia")],
    ),
    s(
        "An invoice over 2,000 euros is overdue: tell #finance at once.",
        |e| e.name == "invoice_overdue" && e.number("total") > 2_000.0,
        &[("chat", "#finance")],
    ),
    s(
        "Paid orders with more than 20 items: warn #warehouse.",
        |e| e.name == "order_paid" && e.number("items") > 20.0,
        &[("chat", "#warehouse")],
    ),
    s(
        "If a form arrives on the topic 'repair', open a task for Jonas and confirm to the sender by e-mail.",
        |e| e.name == "form_sent" && e.get("topic") == "repair",
        &[("task", "Jonas"), ("email", "{email}")],
    ),
    s(
        "Let #finance know about invoices that are 30 days late or more.",
        |e| e.name == "invoice_overdue" && e.number("days_late") >= 30.0,
        &[("chat", "#finance")],
    ),
    s(
        "Reviews that mention 'broken' should land in #support, and Mia gets a task to write back.",
        |e| e.name == "review_posted" && e.get("text").contains("broken"),
        &[("chat", "#support"), ("task", "Mia")],
    ),
    s(
        "We want to hear about every paid order in #sales.",
        |e| e.name == "order_paid",
        &[("chat", "#sales")],
    ),
    s(
        "Thank customers from Denmark by e-mail as soon as they have paid.",
        |e| e.name == "order_paid" && e.get("country") == "Denmark",
        &[("email", "{email}")],
    ),
    s(
        "If fewer than 3 pieces are left, write to buying@fjord.example.",
        |e| e.name == "stock_low" && e.number("left") < 3.0,
        &[("email", "buying@fjord.example")],
    ),
    s(
        "Omar would like a task whenever an order below 10 euros is paid.",
        |e| e.name == "order_paid" && e.number("total") < 10.0,
        &[("task", "Omar")],
    ),
    s(
        "Overdue invoices of 50 euros or less: only an e-mail to the customer.",
        |e| e.name == "invoice_overdue" && e.number("total") <= 50.0,
        &[("email", "{email}")],
    ),
    s(
        "Any contact form that is not about 'press' goes to #support.",
        |e| e.name == "form_sent" && e.get("topic") != "press",
        &[("chat", "#support")],
    ),
];

/// Written after the form and the checks were finished, never used to change them.
pub const UNSEEN: [Sample; 10] = [
    s(
        "Give Lena a task when somebody from Germany orders 20 items or more.",
        |e| e.name == "order_paid" && e.get("country") == "Germany" && e.number("items") >= 20.0,
        &[("task", "Lena")],
    ),
    s(
        "Reviews with fewer than 3 stars: write to the customer by e-mail and tell #quality.",
        |e| e.name == "review_posted" && e.number("stars") < 3.0,
        &[("email", "{email}"), ("chat", "#quality")],
    ),
    s(
        "When a repeat customer spends 1,000 euros or more, say thank you by e-mail.",
        |e| e.name == "order_paid" && e.get("first_order") == "no" && e.number("total") >= 1_000.0,
        &[("email", "{email}")],
    ),
    s(
        "Tell #press when a contact form has the topic 'press'.",
        |e| e.name == "form_sent" && e.get("topic") == "press",
        &[("chat", "#press")],
    ),
    s(
        "If an invoice over 900 euros is more than 29 days overdue, Omar has to call the customer.",
        |e| {
            e.name == "invoice_overdue" && e.number("total") > 900.0 && e.number("days_late") > 29.0
        },
        &[("task", "Omar")],
    ),
    s(
        "As soon as a product is completely out of stock, let #shop know.",
        |e| e.name == "stock_low" && e.number("left") == 0.0,
        &[("chat", "#shop")],
    ),
    s(
        "Every review should be posted in #reviews, whatever it says.",
        |e| e.name == "review_posted",
        &[("chat", "#reviews")],
    ),
    s(
        "Paid orders that do not go to Germany need a customs form: task for Jonas.",
        |e| e.name == "order_paid" && e.get("country") != "Germany",
        &[("task", "Jonas")],
    ),
    s(
        "Whoever asks about our bicycles in the contact form gets an e-mail that we answer within a day.",
        |e| e.name == "form_sent" && e.get("message").contains("bicycles"),
        &[("email", "{email}")],
    ),
    s(
        "When somebody orders for up to 10 euros, ask Mia to check whether it was a test.",
        |e| e.name == "order_paid" && e.number("total") <= 10.0,
        &[("task", "Mia")],
    ),
];
