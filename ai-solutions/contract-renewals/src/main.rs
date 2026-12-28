use contract_renewals::{Plan, SAMPLES, TODAY, ask_directly, plan, read};
use czai::cli::{self, Args};
use czai::date::Date;

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    let today = args
        .value("--today")
        .and_then(|d| Date::parse(&d))
        .unwrap_or(Date::parse(TODAY).expect("a date"));
    if let Some(path) = args.positional().first() {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("{path}: {e}");
            std::process::exit(1);
        });
        let terms = read(llm.as_ref(), &text).unwrap_or_else(|e| cli::fail(e));
        for (field, quote) in &terms.quotes {
            println!("{field}: \"{quote}\"");
        }
        println!("{}", describe(&plan(&terms, today), today));
        return;
    }
    let eval = args.flag("--eval");
    println!("Model: {}\nToday: {today}\n", llm.label());
    let (mut right, mut person, mut wrong, mut direct) = (0, 0, 0, 0);
    let mut rows = Vec::new();
    for s in if eval { &SAMPLES[..] } else { &SAMPLES[..6] } {
        let terms = read(llm.as_ref(), s.text).unwrap_or_else(|e| cli::fail(e));
        let p = plan(&terms, today);
        let expected = s.answer.and_then(Date::parse);
        let given = if let Plan::CancelBy { last_day, .. } = p {
            Some(last_day)
        } else {
            None
        };
        match (&p, given == expected) {
            (Plan::Person(_), _) => person += 1,
            (_, true) => right += 1,
            _ => wrong += 1,
        }
        let order = given.map_or(i64::MAX, |g| g.days());
        let mut row = vec![s.name.to_string(), describe(&p, today)];
        if eval {
            let alone = ask_directly(llm.as_ref(), s.text, today).unwrap_or_else(|e| cli::fail(e));
            direct += usize::from(alone == expected);
            let show = |d: Option<Date>| d.map_or("no deadline".into(), |d| d.to_string());
            row.extend([show(expected), show(alone)]);
        }
        rows.push((order, row));
    }
    rows.sort_by_key(|(order, _)| *order);
    let rows: Vec<Vec<String>> = rows.into_iter().map(|(_, r)| r).collect();
    if eval {
        println!(
            "{}",
            cli::table(
                &[
                    "Contract",
                    "This demo",
                    "Right answer",
                    "Model asked directly"
                ],
                &rows
            )
        );
        println!(
            "\nRight: {right}, left to a person: {person}, wrong: {wrong}, of {}. Model asked directly: {direct} right",
            SAMPLES.len()
        );
    } else {
        println!("{}", cli::table(&["Contract", "What to do"], &rows));
    }
}

fn describe(p: &Plan, today: Date) -> String {
    match p {
        Plan::CancelBy { last_day, then, .. } => {
            format!(
                "cancel by {last_day} ({} days left), or it runs until {then}",
                today.until(*last_day)
            )
        }
        Plan::Ends(d) => format!("ends by itself on {d}"),
        Plan::AnyTime(p) => {
            format!("can be left at any time, {} {:?} notice", p.count, p.unit).to_lowercase()
        }
        Plan::Person(why) => format!("a person must read it: {why}"),
    }
}
