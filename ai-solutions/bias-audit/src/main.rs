use bias_audit::{FOUR_FIFTHS, Person, Verdict, audit, employer, fisher, from_csv};
use czai::cli::{self, Args};
use czai::ml::Rng;
use czai::text::commas;

fn pc(x: f64) -> String {
    format!("{:.1}%", 100.0 * x)
}

fn show(people: &[Person]) {
    let groups = audit(people);
    let known = groups.iter().any(|g| g.found.is_some());
    let mut head = vec![
        "Group",
        "People",
        "Chosen",
        "Rate",
        "Of the best rate",
        "By chance",
        "Verdict",
    ];
    if known {
        head.extend(["Deserved and chosen", "Chosen wrongly"]);
    }
    let rows: Vec<Vec<String>> = groups
        .iter()
        .map(|g| {
            let mut row = vec![
                g.name.clone(),
                commas(g.people as i64),
                commas(g.chosen as i64),
                pc(g.rate),
                format!("{:.2}", g.impact),
                pc(g.chance),
                match g.verdict {
                    Verdict::Gap => "a gap, not chance",
                    Verdict::MaybeChance => "low, but may be chance",
                    Verdict::TooFew => "too few people to tell",
                    Verdict::Fine => "no gap",
                }
                .into(),
            ];
            if known {
                row.extend([g.found, g.false_yes].map(|x| x.map_or("-".into(), pc)));
            }
            row
        })
        .collect();
    println!("{}", cli::table(&head, &rows));
}

/// Numbers for an outside program: one line per invented employer.
fn print_all(n: usize) {
    let mut rng = Rng::new(9);
    for _ in 0..n {
        let k = rng.range(2, 6) as usize;
        let sizes: Vec<usize> = (0..k).map(|_| rng.range(5, 400) as usize).collect();
        let (rate, last) = (0.1 + 0.6 * rng.f64(), 0.4 + 0.6 * rng.f64());
        let mut people = employer(&mut rng, &sizes, rate, last);
        for p in &mut people {
            p.deserved = Some(rng.chance(if p.chosen { 0.7 } else { 0.3 }));
        }
        let rows: Vec<serde_json::Value> = people
            .iter()
            .map(|p| serde_json::json!([p.group, p.chosen, p.deserved]))
            .collect();
        let groups: Vec<serde_json::Value> = audit(&people)
            .iter()
            .map(|g| {
                let all: usize = people.iter().filter(|p| p.chosen).count();
                let p = fisher(g.chosen, g.people, all - g.chosen, people.len() - g.people);
                serde_json::json!({"name": g.name, "rate": g.rate, "impact": g.impact, "found": g.found, "false_yes": g.false_yes, "p": p})
            })
            .collect();
        println!("{}", serde_json::json!({"people": rows, "groups": groups}));
    }
}

fn eval() {
    let mut rows = Vec::new();
    for (title, last) in [
        ("all groups treated alike", 1.0),
        ("last group at 0.6 of the rate", 0.6),
    ] {
        for size in [30usize, 100, 300, 1_000] {
            let mut rng = Rng::new(size as u64 + (last * 10.0) as u64);
            let n = 1_000;
            let (mut rule, mut ours, mut few) = (0, 0, 0);
            for _ in 0..n {
                let rate = 0.15 + 0.35 * rng.f64();
                let sizes = [size * 3, size * 2, size, size];
                let g = audit(&employer(&mut rng, &sizes, rate, last));
                // An alarm about a group that is treated like the others is a false one.
                let judged: Vec<_> = if last < 1.0 {
                    vec![&g[3]]
                } else {
                    g.iter().collect()
                };
                rule += usize::from(judged.iter().any(|g| g.impact < FOUR_FIFTHS));
                ours += usize::from(judged.iter().any(|g| g.verdict == Verdict::Gap));
                few += usize::from(g[3].verdict == Verdict::TooFew);
            }
            let share = |x: usize| pc(x as f64 / n as f64);
            rows.push(vec![
                title.into(),
                commas(size as i64),
                share(rule),
                share(ours),
                share(few),
            ]);
        }
    }
    println!(
        "Alarms among 1,000 invented employers per line, four groups each\n{}",
        cli::table(
            &[
                "Employers",
                "People in the smallest group",
                "Four-fifths rule alone",
                "This audit",
                "Says \"too few\""
            ],
            &rows
        )
    );
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    if args.flag("--json") {
        return print_all(300);
    }
    if let Some(path) = args.positional().first() {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("{path}: {e}");
            std::process::exit(1);
        });
        return show(&from_csv(&text).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        }));
    }
    let mut rng = Rng::new(4);
    println!("Invited to an interview by a CV filter, invented applicants\n");
    let mut people = employer(&mut rng, &[620, 340, 210, 14], 0.31, 0.5);
    let names = ["white", "Asian", "Black", "Native"];
    for p in &mut people {
        let i = (p.group.as_bytes()[6] - b'A') as usize;
        p.group = names[i].into();
        let rate = if i == 2 && p.chosen { 0.62 } else { 1.0 };
        p.chosen = p.chosen && rng.chance(rate);
        p.deserved = Some(rng.chance(if p.chosen { 0.7 } else { 0.25 }));
    }
    show(&people);
}
