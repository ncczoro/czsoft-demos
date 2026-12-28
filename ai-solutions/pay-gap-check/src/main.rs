use czai::cli::{self, Args};
use czai::text::commas;
use pay_gap_check::{COMPANY, Making, Verdict, check, generate, parse, report};

fn eval() {
    // 300 companies; in each category pay is fair or 8 to 12% unfair, whatever the seniority.
    let mut seen = [[0usize; 5]; 3];
    let mut raw_rule = [[0usize; 2]; 3];
    let kinds = [
        "fair, equal experience",
        "fair, men have more experience",
        "8 to 12% less for women",
    ];
    for seed in 0..300u64 {
        let makings: Vec<Making> = kinds
            .iter()
            .enumerate()
            .map(|(k, name)| Making {
                name,
                base: 3500.0,
                size: 80,
                share_women: 0.45,
                unfair: if k == 2 {
                    0.08 + 0.04 * (seed % 5) as f64 / 4.0
                } else {
                    0.0
                },
                seniority: if k == 1 { 6.0 } else { 0.0 },
            })
            .collect();
        for r in check(&generate(&makings, seed)) {
            let k = kinds.iter().position(|n| *n == r.category).expect("a kind");
            let v = match r.verdict {
                Verdict::Fine => 0,
                Verdict::Explained => 1,
                Verdict::Unclear => 2,
                Verdict::Open => 3,
                Verdict::TooSmall => 4,
            };
            seen[k][v] += 1;
            raw_rule[k][usize::from(r.raw.abs() >= 0.05)] += 1;
        }
    }
    let rows: Vec<Vec<String>> = kinds
        .iter()
        .enumerate()
        .map(|(k, name)| {
            let share = |n: usize| format!("{:.0}%", n as f64 / 3.0);
            vec![
                name.to_string(),
                share(raw_rule[k][1]),
                share(seen[k][3]),
                share(seen[k][2]),
                share(seen[k][0] + seen[k][1]),
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &[
                "Pay in the category",
                "Raw gap of 5% or more",
                "Demo: open",
                "unclear",
                "fine or explained"
            ],
            &rows
        )
    );
    println!("\n300 generated companies, 80 people in each category");
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    let people = match args.positional().first() {
        Some(path) => {
            let text = std::fs::read_to_string(path).map_err(|e| e.to_string());
            text.and_then(|t| parse(&t)).unwrap_or_else(|e| {
                eprintln!("{path}: {e}");
                std::process::exit(1);
            })
        }
        None => generate(&COMPANY, 8),
    };
    let r = report(&people);
    println!(
        "{} people. Gap in hourly pay over the whole company: {:.1}% (median {:.1}%)",
        people.len(),
        r.mean_gap * 100.0,
        r.median_gap * 100.0
    );
    let q = r.quarters.map(|q| format!("{:.0}%", q * 100.0));
    println!(
        "Women in each quarter of pay, lowest first: {}\n",
        q.join(", ")
    );
    let rows: Vec<Vec<String>> = check(&people)
        .iter()
        .map(|c| {
            if c.verdict == Verdict::TooSmall {
                return vec![
                    c.category.clone(),
                    "-".into(),
                    "-".into(),
                    "too few women or men to show".into(),
                    String::new(),
                ];
            }
            let what = match c.verdict {
                Verdict::Fine => "below 5%",
                Verdict::Explained => "explained by experience, place and rating",
                Verdict::Open => "needs a reason, or a raise",
                _ => "unclear, look at each person",
            };
            let cost = if c.cost > 0.0 {
                format!("{} a month", commas(c.cost as i64))
            } else {
                String::new()
            };
            vec![
                c.category.clone(),
                format!("{:.1}%", c.raw * 100.0),
                format!("{:.1}% ± {:.1}", c.adjusted * 100.0, c.error * 196.0),
                what.into(),
                cost,
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &[
                "Category",
                "Raw gap",
                "Gap for equal experience, place, rating",
                "Verdict",
                "Cost of closing it"
            ],
            &rows
        )
    );
}
