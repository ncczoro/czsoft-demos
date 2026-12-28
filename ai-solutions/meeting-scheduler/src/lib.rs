//! Finds a time for people on three continents, and shares the early mornings fairly.
//!
//! A language model reads the request: who, how long, which days not. It never works out a date or a time
//! difference; those come from calendar rules in code, tested against the time zone database hour by hour.

use czai::date::Date;
use czai::llm::{self, Error, Llm};
use czai::text::{contains_quote, fold};
use serde_json::{Value, json};

/// When the clocks change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Summer {
    Never,
    /// Last Sunday in March to last Sunday in October, everywhere at 01:00 UTC.
    Europe,
    /// Second Sunday in March to first Sunday in November, at 02:00 local time.
    NorthAmerica,
    /// First Sunday in October to first Sunday in April, at 02:00 standard time.
    SouthEastAustralia,
    /// Last Sunday in September to first Sunday in April, at 02:00 standard time.
    NewZealand,
    /// British Columbia put its clocks forward on 8 March 2026 and has left them there.
    Vancouver,
}

#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub city: &'static str,
    /// Name in the time zone database, for the check.
    pub name: &'static str,
    /// Minutes ahead of UTC in winter.
    pub base: i64,
    pub summer: Summer,
    /// Days off, 0 is Monday.
    pub weekend: [u32; 2],
}

const fn z(
    city: &'static str,
    name: &'static str,
    base: i64,
    summer: Summer,
    weekend: [u32; 2],
) -> Zone {
    Zone {
        city,
        name,
        base,
        summer,
        weekend,
    }
}

pub const ZONES: [Zone; 21] = [
    z("Lisbon", "Europe/Lisbon", 0, Summer::Europe, [5, 6]),
    z("London", "Europe/London", 0, Summer::Europe, [5, 6]),
    z("Berlin", "Europe/Berlin", 60, Summer::Europe, [5, 6]),
    z("Paris", "Europe/Paris", 60, Summer::Europe, [5, 6]),
    z("Athens", "Europe/Athens", 120, Summer::Europe, [5, 6]),
    z("Istanbul", "Europe/Istanbul", 180, Summer::Never, [5, 6]),
    z("Nairobi", "Africa/Nairobi", 180, Summer::Never, [5, 6]),
    z("Dubai", "Asia/Dubai", 240, Summer::Never, [5, 6]),
    z("Riyadh", "Asia/Riyadh", 180, Summer::Never, [4, 5]),
    z("Bengaluru", "Asia/Kolkata", 330, Summer::Never, [5, 6]),
    z("Hanoi", "Asia/Ho_Chi_Minh", 420, Summer::Never, [5, 6]),
    z("Singapore", "Asia/Singapore", 480, Summer::Never, [5, 6]),
    z("Tokyo", "Asia/Tokyo", 540, Summer::Never, [5, 6]),
    z(
        "Sydney",
        "Australia/Sydney",
        600,
        Summer::SouthEastAustralia,
        [5, 6],
    ),
    z(
        "Auckland",
        "Pacific/Auckland",
        720,
        Summer::NewZealand,
        [5, 6],
    ),
    z(
        "São Paulo",
        "America/Sao_Paulo",
        -180,
        Summer::Never,
        [5, 6],
    ),
    z(
        "New York",
        "America/New_York",
        -300,
        Summer::NorthAmerica,
        [5, 6],
    ),
    z(
        "Chicago",
        "America/Chicago",
        -360,
        Summer::NorthAmerica,
        [5, 6],
    ),
    z("Phoenix", "America/Phoenix", -420, Summer::Never, [5, 6]),
    z(
        "Vancouver",
        "America/Vancouver",
        -480,
        Summer::Vancouver,
        [5, 6],
    ),
    z(
        "Los Angeles",
        "America/Los_Angeles",
        -480,
        Summer::NorthAmerica,
        [5, 6],
    ),
];

pub fn zone(city: &str) -> Option<&'static Zone> {
    ZONES.iter().find(|z| z.city == city)
}

/// A moment in minutes since 1 January 1970, UTC.
pub type Moment = i64;

pub fn moment(d: Date, minutes: i64) -> Moment {
    d.days() * 1_440 + minutes
}

/// The nth Sunday of a month; 0 is the last.
fn sunday(year: i32, month: u32, nth: i64) -> Date {
    let first = Date::new(year, month, 1).expect("a first of a month");
    let to = (6 - i64::from(first.weekday())).rem_euclid(7);
    if nth > 0 {
        return first.add_days(to + 7 * (nth - 1));
    }
    let last =
        Date::new(year, month, czai::date::days_in_month(year, month)).expect("a last of a month");
    last.add_days(-(i64::from(last.weekday()) + 1).rem_euclid(7))
}

impl Zone {
    /// Minutes ahead of UTC at a moment.
    pub fn offset(&self, at: Moment) -> i64 {
        // The year where the clocks are; close enough to pick the right two Sundays.
        let year = Date::from_days((at + self.base).div_euclid(1_440)).year;
        let local = |d: Date, minutes: i64| moment(d, minutes) - self.base;
        let summer = match self.summer {
            Summer::Never => false,
            Summer::Vancouver => at >= local(Date::new(2026, 3, 8).expect("a date"), 120),
            Summer::Europe => {
                at >= moment(sunday(year, 3, 0), 60) && at < moment(sunday(year, 10, 0), 60)
            }
            // It ends at 02:00 summer time, which is 01:00 in winter time.
            Summer::NorthAmerica => {
                at >= local(sunday(year, 3, 2), 120) && at < local(sunday(year, 11, 1), 60)
            }
            Summer::SouthEastAustralia => {
                at < local(sunday(year, 4, 1), 120) || at >= local(sunday(year, 10, 1), 120)
            }
            Summer::NewZealand => {
                at < local(sunday(year, 4, 1), 120) || at >= local(sunday(year, 9, 0), 120)
            }
        };
        self.base + if summer { 60 } else { 0 }
    }

    /// Date and minutes since midnight on the wall clock.
    pub fn clock(&self, at: Moment) -> (Date, i64) {
        let t = at + self.offset(at);
        (Date::from_days(t.div_euclid(1_440)), t.rem_euclid(1_440))
    }
}

#[derive(Clone, Debug)]
pub struct Person {
    pub name: &'static str,
    pub city: &'static str,
    /// Taken times.
    pub busy: Vec<(Moment, Moment)>,
}

/// How unpleasant a time is: nothing from 9 to 17, a lot before 7 and after 21.
/// `None`: day off or in the middle of the night.
pub fn pain(p: &Person, from: Moment, minutes: i64) -> Option<f64> {
    let zone = zone(p.city)?;
    let (day, start) = zone.clock(from);
    let end = start + minutes;
    if zone.weekend.contains(&day.weekday())
        || p.busy.iter().any(|(a, b)| from < *b && from + minutes > *a)
    {
        return None;
    }
    if start < 6 * 60 || end > 22 * 60 + 30 {
        return None;
    }
    let early = (9 * 60 - start).max(0) as f64 / 60.0;
    let late = (end - 17 * 60).max(0) as f64 / 60.0;
    Some(early.powf(1.5) + late.powf(1.3))
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub at: Moment,
    pub pain: Vec<f64>,
}

/// All times in the window that everybody can make, best first.
///
/// `debt`: what each person has already put up with; whoever got up early last time comes first now.
pub fn slots(
    people: &[Person],
    minutes: i64,
    from: Moment,
    until: Moment,
    allowed: &dyn Fn(Moment) -> bool,
    debt: &[f64],
) -> Vec<Slot> {
    let mut out: Vec<(f64, Slot)> = (from..=until - minutes)
        .step_by(30)
        .filter(|t| allowed(*t))
        .filter_map(|t| {
            let pain: Vec<f64> = people
                .iter()
                .map(|p| pain(p, t, minutes))
                .collect::<Option<_>>()?;
            // The worst case counts most, then the sum.
            let worst = pain
                .iter()
                .zip(debt)
                .map(|(p, d)| if *p > 0.0 { p + d } else { 0.0 })
                .fold(0.0, f64::max);
            Some((worst + 0.2 * pain.iter().sum::<f64>(), Slot { at: t, pain }))
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.at.cmp(&b.1.at)));
    out.into_iter().map(|(_, s)| s).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When {
    Today,
    Tomorrow,
    ThisWeek,
    NextWeek,
    NextTwoWeeks,
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub people: Vec<String>,
    pub minutes: Option<i64>,
    pub when: When,
    /// 0 is Monday.
    pub only: Vec<u32>,
    pub never: Vec<u32>,
}

const DAYS: [&str; 7] = [
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

/// The model says what is written; it does not count days.
pub fn read(llm: &dyn Llm, text: &str, known: &[&str]) -> Result<Request, Error> {
    let days = json!({"type": "array", "maxItems": 5, "items": {"type": "string", "enum": DAYS}});
    let schema = json!({
        "type": "object",
        "properties": {
            "length": {"type": "string", "maxLength": 40},
            "minutes": {"type": "integer"},
            "not_on": days,
            "only_on": days,
            "when": {"type": "string", "enum": ["today", "tomorrow", "this week", "next week", "next two weeks", "not said"]},
        },
        "required": ["length", "minutes", "not_on", "only_on", "when"],
        "additionalProperties": false,
    });
    let user = format!(
        "Request:\n{text}\n\nlength: the words that say how long the meeting is, copied, or empty.\nminutes: the same in minutes, 0 if it is not said.\n\
         not_on: weekdays on which it must not be. only_on: weekdays the sender names as the only ones possible, otherwise empty.\nwhen: the period."
    );
    let v = llm::ask_json(
        llm,
        "You read a request for a meeting and fill in a form. Leave empty what is not said.",
        &user,
        &schema,
    )?;
    let list = |k: &str| -> Vec<u32> {
        // A weekday counts only if it stands in the request.
        let named = fold(text);
        v[k].as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|d| named.contains(*d))
            .filter_map(|d| DAYS.iter().position(|x| *x == d))
            .map(|i| i as u32)
            .collect()
    };
    let never = list("not_on");
    let length = v["length"].as_str().unwrap_or_default();
    let minutes = v["minutes"]
        .as_i64()
        .filter(|m| (10..=480).contains(m) && contains_quote(text, length));
    // Names are found by code: nobody is invited because a model remembered a name.
    let words = fold(text);
    // A period counts only if a word for it stands in the request. Otherwise the sender is asked.
    let says = |any: &[&str]| any.iter().any(|w| words.contains(w));
    Ok(Request {
        people: known
            .iter()
            .filter(|n| {
                words
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|w| w == fold(n))
            })
            .map(|n| n.to_string())
            .collect(),
        minutes,
        when: match v["when"].as_str() {
            Some("today") if says(&["today", "now", "this morning", "this afternoon"]) => {
                When::Today
            }
            Some("tomorrow") if says(&["tomorrow"]) => When::Tomorrow,
            Some("this week") if says(&["week"]) => When::ThisWeek,
            Some("next week") if says(&["week"]) => When::NextWeek,
            Some("next two weeks") if says(&["week", "days"]) => When::NextTwoWeeks,
            _ => When::Unknown,
        },
        only: list("only_on")
            .into_iter()
            .filter(|d| !never.contains(d))
            .collect(),
        never,
    })
}

/// First and last day of the period, seen from today.
pub fn window(when: When, today: Date) -> (Date, Date) {
    let monday = today.add_days(-i64::from(today.weekday()));
    match when {
        When::Today => (today, today),
        When::Tomorrow => (today.add_days(1), today.add_days(1)),
        When::ThisWeek => (today, monday.add_days(6)),
        When::NextWeek => (monday.add_days(7), monday.add_days(13)),
        When::NextTwoWeeks | When::Unknown => (today.add_days(1), today.add_days(14)),
    }
}

/// An invented team. Calendars are filled with the same seed every time.
pub fn team(today: Date) -> Vec<Person> {
    let mut rng = czai::ml::Rng::new(4);
    [
        ("Ana", "Lisbon"),
        ("Kenji", "Tokyo"),
        ("Priya", "Bengaluru"),
        ("Marcus", "Chicago"),
        ("Lena", "Berlin"),
        ("Omar", "Dubai"),
        ("Zoe", "Sydney"),
        ("Rafael", "São Paulo"),
    ]
    .map(|(name, city)| {
        let zone = zone(city).expect("a known city");
        let busy = (0..15)
            .flat_map(|d| {
                let day = today.add_days(d);
                let mut out = Vec::new();
                for _ in 0..2 {
                    let start = rng.range(18, 33) * 30;
                    let local = moment(day, start) - zone.base;
                    out.push((local, local + rng.range(1, 4) * 30));
                }
                out
            })
            .collect();
        Person { name, city, busy }
    })
    .to_vec()
}

pub struct Sample {
    pub text: &'static str,
    /// In alphabetical order.
    pub people: &'static [&'static str],
    pub minutes: Option<i64>,
    pub when: When,
    pub only: &'static [u32],
    pub never: &'static [u32],
}

const fn r(
    text: &'static str,
    people: &'static [&'static str],
    minutes: Option<i64>,
    when: When,
    only: &'static [u32],
    never: &'static [u32],
) -> Sample {
    Sample {
        text,
        people,
        minutes,
        when,
        only,
        never,
    }
}

/// Invented requests.
pub const REQUESTS: [Sample; 10] = [
    r(
        "Please find 45 minutes next week for Ana, Priya and Kenji. Not on Friday.",
        &["Ana", "Kenji", "Priya"],
        Some(45),
        When::NextWeek,
        &[],
        &[4],
    ),
    r(
        "Marcus and Lena need half an hour this week to go through the offer.",
        &["Lena", "Marcus"],
        Some(30),
        When::ThisWeek,
        &[],
        &[],
    ),
    r(
        "Can we do a quick call tomorrow with Omar and Zoe? 15 minutes are enough.",
        &["Omar", "Zoe"],
        Some(15),
        When::Tomorrow,
        &[],
        &[],
    ),
    r(
        "Workshop with Rafael, Ana and Lena, two hours, some time in the next two weeks, only on a Tuesday or Wednesday.",
        &["Ana", "Lena", "Rafael"],
        Some(120),
        When::NextTwoWeeks,
        &[1, 2],
        &[],
    ),
    r(
        "I'd like to talk to Kenji about the contract.",
        &["Kenji"],
        None,
        When::Unknown,
        &[],
        &[],
    ),
    r(
        "Project review next week: Priya, Omar, Lena. One hour. Monday and Tuesday don't work for us.",
        &["Lena", "Omar", "Priya"],
        Some(60),
        When::NextWeek,
        &[],
        &[0, 1],
    ),
    r(
        "Zoe and Marcus today for 20 minutes, it's urgent.",
        &["Marcus", "Zoe"],
        Some(20),
        When::Today,
        &[],
        &[],
    ),
    r(
        "Ninety minutes with Ana and Rafael next week, Thursday is the only day that works.",
        &["Ana", "Rafael"],
        Some(90),
        When::NextWeek,
        &[3],
        &[],
    ),
    r(
        "Let Omar and Kenji meet this week, but not on Wednesday; three quarters of an hour.",
        &["Kenji", "Omar"],
        Some(45),
        When::ThisWeek,
        &[],
        &[2],
    ),
    r(
        "Kick-off for the new customer with Lena, Priya, Marcus and Ana in the next two weeks. I don't know yet how long it takes.",
        &["Ana", "Lena", "Marcus", "Priya"],
        None,
        When::NextTwoWeeks,
        &[],
        &[],
    ),
];

/// Written after the question was finished, never used to change it.
pub const UNSEEN: [Sample; 10] = [
    r(
        "Zoe and I need to talk about the budget, 25 minutes, ideally tomorrow.",
        &["Zoe"],
        Some(25),
        When::Tomorrow,
        &[],
        &[],
    ),
    r(
        "Could you set up an hour and a half with Priya and Marcus? Any day next week except Thursday.",
        &["Marcus", "Priya"],
        Some(90),
        When::NextWeek,
        &[],
        &[3],
    ),
    r(
        "Interview with the candidate: Lena, Omar, Ana. 50 min. We can only do Monday or Friday next week.",
        &["Ana", "Lena", "Omar"],
        Some(50),
        When::NextWeek,
        &[0, 4],
        &[],
    ),
    r(
        "Rafael asked for a short chat with Kenji.",
        &["Kenji", "Rafael"],
        None,
        When::Unknown,
        &[],
        &[],
    ),
    r(
        "The three of us (Ana, Zoe, Rafael) should look at the numbers today. Ten minutes.",
        &["Ana", "Rafael", "Zoe"],
        Some(10),
        When::Today,
        &[],
        &[],
    ),
    r(
        "Quarterly planning, three hours, in the coming two weeks with Marcus, Priya, Kenji and Lena. Fridays are bad.",
        &["Kenji", "Lena", "Marcus", "Priya"],
        Some(180),
        When::NextTwoWeeks,
        &[],
        &[4],
    ),
    r(
        "Omar wants to show Priya the prototype this week, it takes 40 minutes or so.",
        &["Omar", "Priya"],
        Some(40),
        When::ThisWeek,
        &[],
        &[],
    ),
    r(
        "Marcus can't on Monday and I can't on Tuesday, but let's have the one-hour retro with Lena next week.",
        &["Lena", "Marcus"],
        Some(60),
        When::NextWeek,
        &[],
        &[0, 1],
    ),
    r(
        "Is there a gap of a quarter of an hour for Ana and Omar tomorrow?",
        &["Ana", "Omar"],
        Some(15),
        When::Tomorrow,
        &[],
        &[],
    ),
    r(
        "Please book something with Zoe, Kenji and Rafael within the next two weeks, 75 minutes. Wednesday only.",
        &["Kenji", "Rafael", "Zoe"],
        Some(75),
        When::NextTwoWeeks,
        &[2],
        &[],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn d(s: &str) -> Date {
        Date::parse(s).unwrap()
    }

    #[test]
    fn clocks_change_on_the_right_sundays() {
        let berlin = zone("Berlin").unwrap();
        let at = |s: &str, h: i64, m: i64| berlin.offset(moment(d(s), h * 60 + m));
        // 28 March 2027, 01:00 UTC.
        assert_eq!((at("2027-03-28", 0, 59), at("2027-03-28", 1, 0)), (60, 120));
        assert_eq!((at("2027-10-31", 0, 59), at("2027-10-31", 1, 0)), (120, 60));
        // For two weeks in March New York is one hour closer to Berlin than usual.
        let ny = zone("New York").unwrap();
        let gap = |s: &str| berlin.offset(moment(d(s), 720)) - ny.offset(moment(d(s), 720));
        assert_eq!(
            (gap("2027-03-10"), gap("2027-03-20"), gap("2027-04-01")),
            (360, 300, 360)
        );
        // In January it is summer in Sydney.
        assert_eq!(
            zone("Sydney").unwrap().offset(moment(d("2027-01-10"), 0)),
            660
        );
    }

    #[test]
    fn nobody_is_asked_at_night_on_a_day_off_or_when_busy() {
        let today = d("2026-12-28");
        let people = team(today);
        let list = slots(
            &people[..4],
            45,
            moment(today, 0),
            moment(today.add_days(14), 0),
            &|_| true,
            &[0.0; 4],
        );
        for s in &list {
            for p in &people[..4] {
                let z = zone(p.city).unwrap();
                let (day, start) = z.clock(s.at);
                assert!(!z.weekend.contains(&day.weekday()) && start >= 360 && start + 45 <= 1_350);
                assert!(p.busy.iter().all(|(a, b)| s.at >= *b || s.at + 45 <= *a));
            }
        }
    }

    #[test]
    fn who_got_up_early_last_time_does_not_next_time() {
        let free = |name, city| Person {
            name,
            city,
            busy: vec![],
        };
        let people = [free("Kenji", "Tokyo"), free("Marcus", "Chicago")];
        let window = (moment(d("2027-01-04"), 0), moment(d("2027-01-09"), 0));
        let mut debt = [0.0; 2];
        let mut total = [0.0; 2];
        for _ in 0..10 {
            let s = slots(&people, 60, window.0, window.1, &|_| true, &debt)[0].clone();
            for i in 0..2 {
                debt[i] += s.pain[i];
                total[i] += s.pain[i];
            }
        }
        assert!(
            total[0].max(total[1]) < 1.6 * total[0].min(total[1]),
            "{total:?}"
        );
    }

    #[test]
    fn a_weekday_or_a_length_that_is_not_written_does_not_count() {
        let llm = Scripted::new().json(json!({"length": "an hour", "minutes": 60, "not_on": ["friday", "monday"], "only_on": [], "when": "next week"}));
        let r = read(
            &llm,
            "Can Ana and I meet for 30 minutes next week, not on Friday?",
            &["Ana", "Omar"],
        )
        .unwrap();
        assert_eq!(
            r,
            Request {
                people: vec!["Ana".into()],
                minutes: None,
                when: When::NextWeek,
                only: vec![],
                never: vec![4]
            }
        );
    }

    #[test]
    fn a_period_nobody_named_is_asked_for() {
        let llm = Scripted::new().json(
            json!({"length": "", "minutes": 0, "not_on": [], "only_on": [], "when": "today"}),
        );
        assert_eq!(
            read(&llm, "I'd like to talk to Omar.", &["Omar"])
                .unwrap()
                .when,
            When::Unknown
        );
    }

    #[test]
    fn next_week_starts_on_monday() {
        // 28 December 2026 is a Monday, 3 January 2027 a Sunday.
        assert_eq!(
            window(When::NextWeek, d("2026-12-28")),
            (d("2027-01-04"), d("2027-01-10"))
        );
        assert_eq!(
            window(When::NextWeek, d("2027-01-03")),
            (d("2027-01-04"), d("2027-01-10"))
        );
        assert_eq!(
            window(When::ThisWeek, d("2026-12-30")),
            (d("2026-12-30"), d("2027-01-03"))
        );
    }
}
