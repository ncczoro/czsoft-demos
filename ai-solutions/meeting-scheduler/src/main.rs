use czai::cli::{self, Args};
use czai::date::Date;
use czai::ml::Rng;
use meeting_scheduler::{
    Moment, Person, REQUESTS, Request, Sample, UNSEEN, ZONES, moment, pain, read, slots, team,
    window, zone,
};

const DAY: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

fn show(p: &Person, at: Moment, pain: f64) -> String {
    let (day, m) = zone(p.city).expect("a known city").clock(at);
    let mark = if pain > 3.0 {
        " (hard)"
    } else if pain > 0.0 {
        " (a little early or late)"
    } else {
        ""
    };
    format!(
        "  {:<7} {} {} {:02}:{:02} {}{mark}",
        p.name,
        DAY[day.weekday() as usize],
        day,
        m / 60,
        m % 60,
        p.city
    )
}

/// Every hour of five years in every zone, for a check against the time zone database.
fn offsets() {
    let start = moment(Date::new(2026, 1, 1).expect("a date"), 0) / 60;
    let end = moment(Date::new(2031, 1, 1).expect("a date"), 0) / 60;
    for z in &ZONES {
        let list: Vec<String> = (start..end).map(|h| z.offset(h * 60).to_string()).collect();
        println!("{} {} {}", z.name, start * 3_600, list.join(","));
    }
}

/// Twenty weekly meetings: the organiser's morning, the least trouble, and the least trouble shared.
fn fairness() {
    let first = Date::new(2027, 1, 4).expect("a date");
    let mut rng = Rng::new(1);
    let cities: Vec<&str> = ZONES.iter().map(|z| z.city).collect();
    let trials = 300;
    let mut sums = [[0.0; 3]; 3];
    let mut used = 0;
    for _ in 0..trials {
        let mut pick = cities.clone();
        rng.shuffle(&mut pick);
        let people: Vec<Person> = pick[..3]
            .iter()
            .map(|c| Person {
                name: "x",
                city: zone(c).expect("a known city").city,
                busy: vec![],
            })
            .collect();
        let mut totals = [vec![0.0; 3], vec![0.0; 3], vec![0.0; 3]];
        let mut ok = true;
        for week in 0..20 {
            let from = moment(first.add_days(7 * week), 0);
            let until = from + 7 * 1_440;
            let zero = [0.0; 3];
            // The organiser's best time that is possible for all.
            let own = slots(&people, 60, from, until, &|_| true, &zero)
                .into_iter()
                .min_by(|a, b| a.pain[0].total_cmp(&b.pain[0]).then(a.at.cmp(&b.at)));
            let least = slots(&people, 60, from, until, &|_| true, &zero)
                .into_iter()
                .next();
            let shared = slots(&people, 60, from, until, &|_| true, &totals[2])
                .into_iter()
                .next();
            let (Some(own), Some(least), Some(shared)) = (own, least, shared) else {
                ok = false;
                break;
            };
            for (t, s) in totals.iter_mut().zip([own, least, shared]) {
                t.iter_mut().zip(&s.pain).for_each(|(a, b)| *a += b);
            }
        }
        if !ok {
            continue;
        }
        used += 1;
        for (s, t) in sums.iter_mut().zip(&totals) {
            s[0] += t.iter().sum::<f64>() / 20.0;
            s[1] += t.iter().copied().fold(0.0, f64::max) / 20.0;
            s[2] += (t.iter().copied().fold(0.0, f64::max)
                - t.iter().copied().fold(f64::INFINITY, f64::min))
                / 20.0;
        }
    }
    let rows: Vec<Vec<String>> = [
        "organiser's hours",
        "least trouble each week",
        "shared over the weeks",
    ]
    .iter()
    .zip(sums)
    .map(|(n, s)| {
        std::iter::once(n.to_string())
            .chain(s.map(|x| format!("{:.2}", x / used as f64)))
            .collect()
    })
    .collect();
    println!(
        "{used} of {trials} teams of three from random cities, 20 weekly meetings; the others share no hour between 6 and 22:30"
    );
    println!(
        "{}",
        cli::table(
            &[
                "Trouble per meeting",
                "All together",
                "Person hit hardest",
                "Hardest minus luckiest"
            ],
            &rows
        )
    );
}

fn right(r: &Request, s: &Sample) -> [bool; 4] {
    let mut names: Vec<&str> = r.people.iter().map(String::as_str).collect();
    names.sort_unstable();
    [
        names == s.people,
        r.minutes == s.minutes,
        r.when == s.when,
        r.only == s.only && r.never == s.never,
    ]
}

fn main() {
    let args = Args::parse();
    if args.flag("--json") {
        return offsets();
    }
    if args.flag("--fair") {
        return fairness();
    }
    let today = Date::new(2026, 12, 28).expect("a date");
    let people = team(today);
    let names: Vec<&str> = people.iter().map(|p| p.name).collect();
    let llm = cli::model_or_exit();
    if args.flag("--eval") {
        for (title, list) in [
            ("Used while writing the question", &REQUESTS[..]),
            ("Written afterwards", &UNSEEN[..]),
        ] {
            let (mut fields, mut all) = (0, 0);
            for s in list {
                let r = read(llm.as_ref(), s.text, &names).unwrap_or_else(|e| cli::fail(e));
                let ok = right(&r, s);
                fields += ok.iter().filter(|x| **x).count();
                all += usize::from(ok.iter().all(|x| *x));
                if !ok.iter().all(|x| *x) {
                    println!("{}\n  {r:?}", s.text);
                }
            }
            println!(
                "{title}: {all} of {} requests read without a mistake, {fields} of {} fields\n",
                list.len(),
                list.len() * 4
            );
        }
        return;
    }
    let own = args.positional().join(" ");
    let text = if own.is_empty() {
        REQUESTS[0].text.to_string()
    } else {
        own
    };
    println!("{text}\n");
    let r = read(llm.as_ref(), &text, &names).unwrap_or_else(|e| cli::fail(e));
    let there: Vec<Person> = people
        .iter()
        .filter(|p| r.people.iter().any(|n| n == p.name))
        .cloned()
        .collect();
    let minutes = r.minutes.unwrap_or(30);
    let (from, to) = window(r.when, today);
    println!(
        "{} people, {minutes} minutes{}, {from} to {to}\n",
        there.len(),
        if r.minutes.is_none() {
            " (not said)"
        } else {
            ""
        }
    );
    let allowed = |t: Moment| {
        // Dates and weekdays are meant where the first person named lives.
        let date = zone(there[0].city).expect("a known city").clock(t).0;
        let day = date.weekday();
        date >= from
            && date <= to
            && !r.never.contains(&day)
            && (r.only.is_empty() || r.only.contains(&day))
    };
    if there.is_empty() {
        println!("Who should take part? I know {}.", names.join(", "));
        return;
    }
    let list = slots(
        &there,
        minutes,
        moment(from, 0) - 720,
        moment(to, 1_440) + 720,
        &allowed,
        &vec![0.0; there.len()],
    );
    if list.is_empty() {
        println!(
            "No time suits everybody between 6:00 and 22:30. Meet in two groups, or without a call."
        );
    }
    for (i, s) in list.iter().take(3).enumerate() {
        println!("Proposal {}", i + 1);
        for p in &there {
            println!("{}", show(p, s.at, pain(p, s.at, minutes).unwrap_or(0.0)));
        }
    }
}
