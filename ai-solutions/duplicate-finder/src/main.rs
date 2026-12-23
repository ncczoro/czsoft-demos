use czai::cli::{self, Args};
use duplicate_finder::{deduplicate, evaluate, generate};

fn main() {
    let args = Args::parse();
    let customers: usize = args
        .value("--customers")
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);
    let records = generate(customers, 0.3, 42);
    let started = std::time::Instant::now();
    let outcome = deduplicate(&records);
    let elapsed = started.elapsed();
    let n = records.len();
    let by_id = |id: usize| &records[id];

    println!("{n} records from {customers} customers (synthetic).");
    println!(
        "Compared {} candidate pairs instead of {} ({:.2}%), in {:.0} ms.",
        outcome.compared,
        n * (n - 1) / 2,
        100.0 * outcome.compared as f64 / (n * (n - 1) / 2) as f64,
        elapsed.as_secs_f64() * 1000.0
    );
    println!(
        "{} groups merged automatically, {} pairs for a person to check.\n",
        outcome.clusters.len(),
        outcome.review.len()
    );

    println!("Merged (first 5):");
    for m in outcome.merged.iter().take(5) {
        println!(
            "  {:.2}  \"{}\" + \"{}\"  ({})",
            m.score,
            by_id(m.a).name,
            by_id(m.b).name,
            m.reasons.join(", ")
        );
    }
    println!("\nFor a person (first 5):");
    for m in outcome.review.iter().take(5) {
        println!(
            "  {:.2}  \"{}\" ({}) + \"{}\" ({})  ({})",
            m.score,
            by_id(m.a).name,
            by_id(m.a).phone,
            by_id(m.b).name,
            by_id(m.b).phone,
            m.reasons.join(", ")
        );
    }

    if args.flag("--eval") {
        let rows: Vec<Vec<String>> = (1..=5u64)
            .map(|seed| {
                let records = generate(customers, 0.3, seed);
                let outcome = deduplicate(&records);
                let (p, r, truth) = evaluate(&records, &outcome);
                vec![
                    seed.to_string(),
                    records.len().to_string(),
                    truth.to_string(),
                    cli::percent(p),
                    cli::percent(r),
                    outcome.review.len().to_string(),
                ]
            })
            .collect();
        println!(
            "\n{}",
            cli::table(
                &[
                    "seed",
                    "records",
                    "true duplicate pairs",
                    "precision",
                    "recall",
                    "for a person"
                ],
                &rows
            )
        );
    }
}
