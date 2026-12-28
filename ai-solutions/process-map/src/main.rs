use czai::cli::{self, Args};
use process_map::{
    REAL, RULES, arrows, bottlenecks, cases, deviations, generate, main_flow, parse, variants,
};
use std::collections::BTreeMap;

fn days(hours: f64) -> String {
    if hours < 48.0 {
        format!("{hours:.0} h")
    } else {
        format!("{:.1} days", hours / 24.0)
    }
}

fn eval() {
    let mut rows = Vec::new();
    for noise in [0.0, 0.05, 0.10, 0.20] {
        let (mut planted_n, mut hit, mut extra, mut raw, mut main, mut wrong) = (0, 0, 0, 0, 0, 0);
        let seeds = 10;
        for seed in 0..seeds {
            let (events, planted) = generate(1000, noise, seed);
            let c = cases(&events);
            let found = deviations(&c, &RULES);
            planted_n += planted.deviations.len();
            hit += planted
                .deviations
                .iter()
                .filter(|p| found.contains(p))
                .count();
            extra += found
                .iter()
                .filter(|f| !planted.deviations.contains(f))
                .count();
            let all = arrows(&c);
            raw += all.len();
            let drawn = main_flow(&all, c.len(), 0.05);
            // The five steps in order and the loop back to the order, which is two arrows.
            let has = |pair: &(&str, &str)| {
                drawn
                    .iter()
                    .any(|a| (a.from.as_str(), a.to.as_str()) == *pair)
            };
            main += REAL
                .iter()
                .enumerate()
                .filter(|(i, pair)| !matches!(i, 5 | 8) && has(pair))
                .count();
            wrong += drawn
                .iter()
                .filter(|a| !REAL.contains(&(a.from.as_str(), a.to.as_str())))
                .count();
        }
        rows.push(vec![
            format!("{:.0}%", noise * 100.0),
            format!("{hit} of {planted_n}"),
            extra.to_string(),
            format!("{:.0}", raw as f64 / seeds as f64),
            format!("{main} of {}", 7 * seeds),
            wrong.to_string(),
        ]);
    }
    println!(
        "{}",
        cli::table(
            &[
                "Cases with a wrong time",
                "Planted deviations found",
                "Others reported",
                "Arrows in the raw log",
                "Main arrows and the loop drawn",
                "Wrong arrows drawn"
            ],
            &rows
        )
    );
    println!("\nten logs of 1,000 purchases per row");
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    let events = match args.positional().first() {
        Some(path) => {
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
                eprintln!("{path}: {e}");
                std::process::exit(1);
            });
            parse(&text).unwrap_or_else(|e| {
                eprintln!("{path}: {e}");
                std::process::exit(1);
            })
        }
        None => generate(1000, 0.05, 1).0,
    };
    let c = cases(&events);
    println!(
        "{} events, {} cases, {} different orders of steps\n",
        events.len(),
        c.len(),
        variants(&c).len()
    );
    let all = arrows(&c);
    let rows: Vec<Vec<String>> = main_flow(&all, c.len(), 0.05)
        .iter()
        .map(|a| {
            vec![
                a.from.clone(),
                "→".into(),
                a.to.clone(),
                a.cases.to_string(),
                days(a.wait),
                days(a.slow),
            ]
        })
        .collect();
    println!(
        "{}\n",
        cli::table(
            &[
                "From",
                "",
                "To",
                "Cases",
                "Typical wait",
                "1 in 10 waits over"
            ],
            &rows
        )
    );
    println!("Where the time goes:");
    for b in bottlenecks(&c).iter().take(3) {
        print!("  {:.0}% between {} and {}", b.share * 100.0, b.from, b.to);
        match &b.person {
            Some((p, a, o)) => {
                println!("; {p}'s cases wait {}, the others' {}", days(*a), days(*o))
            }
            None => println!(),
        }
    }
    let mut kinds: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for d in deviations(&c, &RULES) {
        let kind = if d.message.contains(" did both ") {
            "The same person did Request and Approve".into()
        } else {
            d.message
        };
        kinds.entry(kind).or_default().push(d.case);
    }
    println!("\nCases that break a rule:");
    for (kind, list) in kinds {
        println!(
            "  {kind}: {} (for example {})",
            list.len(),
            list[..list.len().min(3)].join(", ")
        );
    }
}
