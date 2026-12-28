//! Finds the last day on which each contract can still be cancelled.
//!
//! A language model finds the sentences that set the start, the term, the renewal and the notice
//! period, and copies them. Code checks that the sentence is in the contract and that the date or the
//! number is in the sentence, and then does the calendar work itself. The model never computes a date.

use czai::date::{Date, days_in_month};
use czai::llm::{self, Error, Llm};
use czai::text::{contains_quote, fold, numbers_in, words};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    Days,
    Weeks,
    Months,
    Years,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Period {
    pub count: i64,
    pub unit: Unit,
}

impl Period {
    fn parse(count: i64, unit: &str) -> Option<Self> {
        let unit = match unit.trim_end_matches('s') {
            "day" => Unit::Days,
            "week" => Unit::Weeks,
            "month" => Unit::Months,
            "year" => Unit::Years,
            _ => return None,
        };
        (count > 0).then_some(Self { count, unit })
    }

    /// The date `times` periods after `from`; the 31st becomes the last day of a shorter month.
    pub fn after(self, from: Date, times: i64) -> Date {
        let n = self.count * times;
        match self.unit {
            Unit::Days => from.add_days(n),
            Unit::Weeks => from.add_days(7 * n),
            Unit::Months => add_months(from, n),
            Unit::Years => add_months(from, 12 * n),
        }
    }
}

fn add_months(d: Date, n: i64) -> Date {
    let months = i64::from(d.year) * 12 + i64::from(d.month) - 1 + n;
    let (year, month) = (
        months.div_euclid(12) as i32,
        months.rem_euclid(12) as u32 + 1,
    );
    Date::new(year, month, d.day.min(days_in_month(year, month))).expect("a day of that month")
}

/// What the contract says, each with the sentence it was read from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Terms {
    pub start: Option<Date>,
    pub initial: Option<Period>,
    /// None when the contract does not renew by itself.
    pub renewal: Option<Period>,
    pub notice: Option<Period>,
    pub quotes: Vec<(&'static str, String)>,
    /// Fields the model gave without a sentence that proves them.
    pub unread: Vec<&'static str>,
}

const SYSTEM: &str = "You read one contract and copy out the clauses that decide how long it runs. \
start: the date the contract begins (effective or commencement date, not the signature date), as YYYY-MM-DD. \
initial: the length of the first term. renewal: the length of each automatic extension. notice: how long before the end \
of a term, or before leaving, notice must be given. For each give count, unit (days, weeks, months, years) and quote: the \
words of the contract that say it, copied character for character, including the number. If the contract does not say it, \
use count 0, unit none and an empty quote. If an amendment changes a clause, use the amendment. Never calculate.";

fn schema() -> Value {
    let text = json!({"type": "string"});
    let period = json!({
        "type": "object",
        "properties": {
            "count": {"type": "integer"},
            "unit": {"type": "string", "enum": ["days", "weeks", "months", "years", "none"]},
            "quote": text
        },
        "required": ["count", "unit", "quote"],
        "additionalProperties": false
    });
    json!({
        "type": "object",
        "properties": {
            "start": {"type": "object", "properties": {"date": text, "quote": text}, "required": ["date", "quote"], "additionalProperties": false},
            "initial": period, "renewal": period, "notice": period
        },
        "required": ["start", "initial", "renewal", "notice"],
        "additionalProperties": false
    })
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

/// True if the sentence really contains this date, in words or in figures.
fn says_date(quote: &str, d: Date) -> bool {
    let w = words(quote);
    let has = |n: i64| {
        w.iter()
            .any(|x| x.trim_end_matches(|c: char| c.is_alphabetic()).parse() == Ok(n))
    };
    let month = MONTHS[d.month as usize - 1];
    let named = w
        .iter()
        .any(|x| x.len() >= 3 && month.starts_with(x.as_str()));
    has(i64::from(d.year)) && has(i64::from(d.day)) && (named || has(i64::from(d.month)))
}

const NUMBERS: [&str; 13] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    "eleven", "twelve",
];
const MORE: [(&str, i64); 11] = [
    ("fourteen", 14),
    ("fifteen", 15),
    ("eighteen", 18),
    ("thirty", 30),
    ("sixty", 60),
    ("ninety", 90),
    ("a", 1),
    ("an", 1),
    ("each", 1),
    ("another", 1),
    ("successive", 1),
];

/// True if the sentence contains this number together with its unit: "ninety (90) days", "a year".
fn says_period(quote: &str, p: Period) -> bool {
    let w = words(quote);
    let unit = match p.unit {
        Unit::Days => "day",
        Unit::Weeks => "week",
        Unit::Months => "month",
        Unit::Years => "year",
    };
    let unit_said = w.iter().any(|x| x.starts_with(unit))
        || (p.unit == Unit::Years && fold(quote).contains("annual"));
    let word = NUMBERS.get(p.count as usize).copied();
    let count_said = numbers_in(quote).contains(&(p.count as f64))
        || w.iter()
            .any(|x| Some(x.as_str()) == word || MORE.contains(&(x.as_str(), p.count)))
        || (p.count == 1 && fold(quote).contains("annual"));
    unit_said && count_said
}

pub fn read(llm: &dyn Llm, contract: &str) -> Result<Terms, Error> {
    let v = llm::ask_json(llm, SYSTEM, contract, &schema())?;
    let mut out = Terms::default();
    let quote = |f: &str| {
        v[f]["quote"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string()
    };
    let q = quote("start");
    match Date::parse(v["start"]["date"].as_str().unwrap_or_default()) {
        Some(d) if contains_quote(contract, &q) && says_date(&q, d) => {
            out.start = Some(d);
            out.quotes.push(("start", q));
        }
        _ => out.unread.push("start"),
    }
    for name in ["initial", "renewal", "notice"] {
        let q = quote(name);
        let Some(p) = Period::parse(
            v[name]["count"].as_i64().unwrap_or(0),
            v[name]["unit"].as_str().unwrap_or(""),
        ) else {
            continue;
        };
        if contains_quote(contract, &q) && says_period(&q, p) {
            match name {
                "initial" => out.initial = Some(p),
                "renewal" => out.renewal = Some(p),
                _ => out.notice = Some(p),
            }
            out.quotes.push((name, q));
        } else {
            out.unread.push(name);
        }
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
    /// Cancel by this day, or the contract runs on until `then`.
    CancelBy {
        last_day: Date,
        end: Date,
        then: Date,
    },
    /// Ends by itself.
    Ends(Date),
    /// No fixed end: it can be left at any time with this much notice.
    AnyTime(Period),
    /// A person has to read it, for this reason.
    Person(String),
}

/// The next deadline after `today`.
pub fn plan(t: &Terms, today: Date) -> Plan {
    if !t.unread.is_empty() {
        return Plan::Person(format!("could not prove: {}", t.unread.join(", ")));
    }
    let (start, initial) = match (t.start, t.initial, t.notice) {
        (Some(s), Some(i), _) => (s, i),
        (_, None, Some(n)) => return Plan::AnyTime(n),
        (None, ..) => return Plan::Person("no start date".into()),
        _ => return Plan::Person("no term and no notice period".into()),
    };
    // A year from 1 March ends on the last day of February.
    let first_end = initial.after(start, 1).add_days(-1);
    let Some(renewal) = t.renewal else {
        return if first_end < today {
            Plan::Person(format!("ended on {first_end}"))
        } else {
            Plan::Ends(first_end)
        };
    };
    let Some(notice) = t.notice else {
        return Plan::Person("renews by itself, but no notice period was found".into());
    };
    for round in 0.. {
        let end = renewal.after(first_end.add_days(1), round).add_days(-1);
        let last_day = match notice.unit {
            Unit::Months | Unit::Years => notice.after(end.add_days(1), -1).add_days(-1),
            _ => notice.after(end, -1),
        };
        if last_day >= today {
            return Plan::CancelBy {
                last_day,
                end,
                then: renewal.after(first_end.add_days(1), round + 1).add_days(-1),
            };
        }
    }
    unreachable!("rounds do not end")
}

/// The same question put to the model directly, for comparison.
pub fn ask_directly(llm: &dyn Llm, contract: &str, today: Date) -> Result<Option<Date>, Error> {
    let schema = json!({"type": "object", "properties": {"last_day": {"type": "string"}}, "required": ["last_day"], "additionalProperties": false});
    let system = "You read one contract. Say on which day at the latest notice must be given so that the contract does not renew, \
        looking at the next deadline that has not passed yet. Answer with last_day as YYYY-MM-DD, or an empty string if the contract \
        does not renew by itself or can be left at any time.";
    let v = llm::ask_json(
        llm,
        system,
        &format!("Today is {today}.\n\n{contract}"),
        &schema,
    )?;
    Ok(Date::parse(v["last_day"].as_str().unwrap_or_default()))
}

pub struct Sample {
    pub name: &'static str,
    pub text: &'static str,
    /// The last day to cancel; None if there is no such day.
    pub answer: Option<&'static str>,
}

pub const TODAY: &str = "2026-12-28";

/// Invented contracts in the styles of different countries.
pub const SAMPLES: [Sample; 14] = [
    Sample {
        name: "Cloud telephony",
        answer: Some("2027-04-30"),
        text: "MASTER SERVICE AGREEMENT between Example Voice Ltd and the Customer, signed on 12 June 2024.\n1. This Agreement takes effect on 1 August 2024 (the \"Effective Date\") and continues for an initial term of twelve (12) months.\n2. Thereafter it renews automatically for successive periods of twelve (12) months, unless either party gives written notice of non-renewal at least ninety-two (92) days before the end of the then-current term.\n3. Invoices are payable within 30 days.",
    },
    Sample {
        name: "Office cleaning",
        answer: Some("2026-12-31"),
        text: "Cleaning contract. The services start on 1 April 2025 and are agreed for a period of two years. If the contract is not terminated three months before it expires, it is extended by a further year each time. Notice must be in writing. The monthly fee is EUR 1,150 and may rise by at most 3 % a year.",
    },
    Sample {
        name: "Coffee machine lease",
        answer: Some("2027-08-16"),
        text: "RENTAL AGREEMENT 7731\nCommencement date: 15 October 2023\nMinimum term: 48 months\nThis agreement renews for periods of 6 months unless cancelled no later than 59 days prior to the end of the minimum term or any renewal period.\nMaintenance is carried out every 90 days.",
    },
    Sample {
        name: "Design software",
        answer: Some("2027-01-29"),
        text: "Order form. Subscription start: March 1, 2026. Subscription term: 1 year. Auto-renewal: yes, 1 year. Customer may opt out of the renewal by notice given at least 30 days before the end of the term. Payment terms: net 45 days. Uptime 99.9 %.",
    },
    Sample {
        name: "Warehouse forklift",
        answer: None,
        text: "HIRE CONTRACT. The machine is handed over on 5 May 2026. The hire runs for 18 months from handover and ends without notice being required. An extension needs a new written agreement. The hirer reports damage within 2 days.",
    },
    Sample {
        name: "Bookkeeping retainer",
        answer: None,
        text: "ENGAGEMENT LETTER. We begin work on 1 January 2022. The engagement has no fixed end. Either side may end it at any time with one month's notice. Our invoices are due within 14 days.",
    },
    Sample {
        name: "Security monitoring, amended",
        answer: Some("2027-05-02"),
        text: "MONITORING AGREEMENT. Start date 1 July 2023. Initial term three years, renewing for one year at a time. Notice of termination: 30 days before the end of the term.\n\nAMENDMENT No. 1, dated 14 February 2025. In the clause on termination, the notice period of 30 days is replaced by a notice period of 59 days before the end of the term. All other terms stay as they are.",
    },
    Sample {
        name: "Gym benefit",
        answer: Some("2027-03-31"),
        text: "Corporate wellness plan. Valid from 01 November 2025 for an initial period of six (6) months, extended by six (6) months at a time unless cancelled one month before the end of the period. At least 10 employees must take part. Fee: GBP 24 per employee per month.",
    },
    Sample {
        name: "Freight framework",
        answer: Some("2027-09-30"),
        text: "FRAMEWORK AGREEMENT ON TRANSPORT. Clause 14 (Duration). This framework agreement enters into force on 1 January 2025 and is concluded for three years. It is tacitly renewed for periods of one year, unless terminated by registered letter with a notice period of three months before the expiry date. Clause 15. Claims for damage are made within seven days of delivery.",
    },
    Sample {
        name: "Water coolers",
        answer: Some("2027-01-10"),
        text: "Service terms. Your plan began on 8 February 2024. Minimum period: 12 months. After that your plan rolls over every 12 months. To stop it, tell us at least 4 weeks before the period ends. We deliver every 2 weeks.",
    },
    Sample {
        name: "Trade fair stand",
        answer: None,
        text: "STAND RENTAL. The stand is rented for the fair from 9 March 2027 to 12 March 2027. Assembly starts on 6 March 2027. Cancellation less than 60 days before the fair costs 80 % of the fee. The contract does not renew.",
    },
    Sample {
        name: "Data feed",
        answer: Some("2027-01-15"),
        text: "DATA LICENCE. Effective as of 16 April 2024. Initial Term: thirty-six (36) months. Renewal: automatic, twelve (12) months each. Non-renewal: written notice of not less than ninety (90) days prior to expiry. Either party may audit usage on 10 days' notice. Fees rise by 4 % on each renewal.",
    },
    Sample {
        name: "Printer service, notice missing",
        answer: None,
        text: "PRINTER SERVICE. The agreement starts on 1 September 2025 with a term of 1 year and is renewed automatically by 1 year. The notice period is set out in the general terms, which are available on request. Response time: 8 working hours.",
    },
    Sample {
        name: "Laundry service",
        answer: Some("2027-06-30"),
        text: "Supply and laundry of work clothes. Beginning: 1 January 2024. Duration: 2 years, prolonged by 2 years if notice is not given 6 months before the end. Price per set and week: CHF 9.80. Lost items are charged after 4 weeks.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn d(s: &str) -> Date {
        Date::parse(s).unwrap()
    }

    fn terms(
        start: &str,
        initial: (i64, &str),
        renewal: (i64, &str),
        notice: (i64, &str),
    ) -> Terms {
        let p = |(n, u)| Period::parse(n, u);
        Terms {
            start: Date::parse(start),
            initial: p(initial),
            renewal: p(renewal),
            notice: p(notice),
            ..Terms::default()
        }
    }

    fn last_day(t: &Terms, today: &str) -> String {
        match plan(t, d(today)) {
            Plan::CancelBy { last_day, .. } => last_day.to_string(),
            other => format!("{other:?}"),
        }
    }

    #[test]
    fn the_calendar_is_right() {
        let yearly = terms("2024-03-01", (1, "years"), (1, "years"), (90, "days"));
        assert_eq!(last_day(&yearly, "2024-06-01"), "2024-11-30");
        // On the last day it still counts; a day later the next year does.
        assert_eq!(last_day(&yearly, "2024-11-30"), "2024-11-30");
        assert_eq!(last_day(&yearly, "2024-12-01"), "2025-11-30");
        // Three months before the end of February is the end of November.
        assert_eq!(
            last_day(
                &terms("2024-03-01", (1, "years"), (1, "years"), (3, "months")),
                "2024-06-01"
            ),
            "2024-11-30"
        );
        // A leap year, and a month without a 31st.
        assert_eq!(
            last_day(
                &terms("2027-03-01", (12, "months"), (1, "months"), (1, "days")),
                "2028-02-01"
            ),
            "2028-02-28"
        );
        assert_eq!(add_months(d("2026-01-31"), 1).to_string(), "2026-02-28");
        assert_eq!(add_months(d("2026-01-31"), -2).to_string(), "2025-11-30");
    }

    #[test]
    fn contracts_without_a_deadline_are_told_apart() {
        let today = d("2026-12-28");
        assert_eq!(
            plan(
                &terms("2026-05-05", (18, "months"), (0, "none"), (0, "none")),
                today
            ),
            Plan::Ends(d("2027-11-04"))
        );
        assert!(matches!(
            plan(
                &terms("2022-01-01", (0, "none"), (0, "none"), (1, "months")),
                today
            ),
            Plan::AnyTime(_)
        ));
        assert!(matches!(
            plan(
                &terms("2025-09-01", (1, "years"), (1, "years"), (0, "none")),
                today
            ),
            Plan::Person(_)
        ));
        assert!(matches!(
            plan(
                &terms("2020-01-01", (1, "years"), (0, "none"), (0, "none")),
                today
            ),
            Plan::Person(_)
        ));
    }

    fn answer(start: (&str, &str), notice: (i64, &str, &str)) -> Scripted {
        let p = |(n, u, q): (i64, &str, &str)| json!({"count": n, "unit": u, "quote": q});
        Scripted::new().json(json!({
            "start": {"date": start.0, "quote": start.1},
            "initial": p((1, "years", "one year")), "renewal": p((1, "years", "renews each year")), "notice": p(notice)
        }))
    }

    #[test]
    fn a_number_that_is_not_in_the_sentence_is_refused() {
        let contract = "Starts on 1 March 2024 for one year and renews each year unless ended ninety (90) days before.";
        let ok = ("2024-03-01", "Starts on 1 March 2024");
        let t = read(
            &answer(ok, (90, "days", "ninety (90) days before")),
            contract,
        )
        .unwrap();
        assert!(t.unread.is_empty(), "{t:?}");
        assert_eq!(last_day(&t, "2024-06-01"), "2024-11-30");
        let wrong_number = read(
            &answer(ok, (60, "days", "ninety (90) days before")),
            contract,
        )
        .unwrap();
        assert_eq!(wrong_number.unread, ["notice"]);
        assert!(matches!(
            plan(&wrong_number, d("2024-06-01")),
            Plan::Person(_)
        ));
        let invented = read(&answer(ok, (30, "days", "30 days before")), contract).unwrap();
        assert_eq!(invented.unread, ["notice"]);
        let wrong_day = read(
            &answer(
                ("2024-03-31", "Starts on 1 March 2024"),
                (90, "days", "ninety (90) days"),
            ),
            contract,
        )
        .unwrap();
        assert_eq!(wrong_day.unread, ["start"]);
    }

    #[test]
    fn the_expected_answers_follow_from_the_texts() {
        // The terms of every sample with a deadline, read by a person.
        let by_hand = [
            ("2024-08-01", (12, "months"), (12, "months"), (92, "days")),
            ("2025-04-01", (2, "years"), (1, "years"), (3, "months")),
            ("2023-10-15", (48, "months"), (6, "months"), (59, "days")),
            ("2026-03-01", (1, "years"), (1, "years"), (30, "days")),
            ("2023-07-01", (3, "years"), (1, "years"), (59, "days")),
            ("2025-11-01", (6, "months"), (6, "months"), (1, "months")),
            ("2025-01-01", (3, "years"), (1, "years"), (3, "months")),
            ("2024-02-08", (12, "months"), (12, "months"), (4, "weeks")),
            ("2024-04-16", (36, "months"), (12, "months"), (90, "days")),
            ("2024-01-01", (2, "years"), (2, "years"), (6, "months")),
        ];
        let with_deadline: Vec<&Sample> = SAMPLES.iter().filter(|s| s.answer.is_some()).collect();
        assert_eq!(by_hand.len(), with_deadline.len());
        for ((start, initial, renewal, notice), s) in by_hand.into_iter().zip(with_deadline) {
            assert_eq!(
                last_day(&terms(start, initial, renewal, notice), TODAY),
                s.answer.unwrap(),
                "{}",
                s.name
            );
        }
    }
}
