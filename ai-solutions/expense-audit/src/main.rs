use czai::cli::{self, Args};
use expense_audit::{Rule, audit, generate, naive_duplicates};

fn main() {
    let args = Args::parse();
    let seed = args
        .value("--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    let (claims, planted) = generate(seed);
    let flags = audit(&claims);
    let mut rows = Vec::new();
    for rule in Rule::ALL {
        let truth: Vec<usize> = planted
            .iter()
            .filter(|p| p.1 == rule)
            .map(|p| p.0)
            .collect();
        let mut found: Vec<usize> = flags
            .iter()
            .filter(|f| f.rule == rule)
            .map(|f| f.claim)
            .collect();
        found.sort();
        found.dedup();
        let hits = truth.iter().filter(|t| found.contains(t)).count();
        rows.push(vec![
            rule.describe().to_string(),
            truth.len().to_string(),
            found.len().to_string(),
            hits.to_string(),
            (found.len() - hits).to_string(),
        ]);
    }
    let total: i64 = claims.iter().map(|c| c.amount).sum();
    println!(
        "{} claims from 20 people, {} đ in all (seed {seed})\n",
        claims.len(),
        czai::text::group_thousands(total)
    );
    println!(
        "{}",
        cli::table(
            &["Rule", "Planted", "Flagged", "Planted found", "Other flags"],
            &rows
        )
    );
    println!("\nExamples:");
    for rule in Rule::ALL {
        if let Some(f) = flags.iter().find(|f| f.rule == rule) {
            println!("  claim {:>4}: {}: {}", f.claim, rule.describe(), f.reason);
        }
    }
    let planted_dups: Vec<usize> = planted
        .iter()
        .filter(|p| matches!(p.1, Rule::Duplicate))
        .map(|p| p.0)
        .collect();
    let naive = naive_duplicates(&claims);
    let naive_hits = naive.iter().filter(|c| planted_dups.contains(c)).count();
    println!(
        "\n\"Same person, vendor and amount within 30 days\": {} flagged, {} of the {} planted duplicates, {} honest claims (mostly daily taxi rides).",
        naive.len(),
        naive_hits,
        planted_dups.len(),
        naive.len() - naive_hits
    );
}
