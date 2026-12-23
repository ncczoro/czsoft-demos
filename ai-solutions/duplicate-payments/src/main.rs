use czai::cli::Args;
use czai::text::format_vnd;
use duplicate_payments::{
    NumberMatch, compare_numbers, find_duplicates, generate, same_amount, system_check,
};

fn main() {
    let args = Args::parse();
    let seed = args
        .value("--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    let (suppliers, entries, planted) = generate(seed);
    let pairs = find_duplicates(&suppliers, &entries);
    let found: Vec<(usize, usize)> = pairs.iter().map(|p| (p.first, p.second)).collect();
    let hits = planted.iter().filter(|p| found.contains(p)).count();
    let missed: Vec<&(usize, usize)> = planted.iter().filter(|p| !found.contains(p)).collect();
    let at_stake: i64 = planted
        .iter()
        .filter(|p| found.contains(p))
        .map(|p| entries[p.1].amount)
        .sum();
    println!(
        "{} supplier records ({} entered twice), {} invoices, {} planted duplicates (seed {seed})\n",
        suppliers.len(),
        10,
        entries.len(),
        planted.len()
    );
    for p in pairs.iter().take(6) {
        println!("  #{} and #{}: {}", p.first, p.second, p.reason);
    }
    println!(
        "\nFound {hits} of {} planted duplicates ({} at stake); {} other pairs flagged.",
        planted.len(),
        format_vnd(at_stake),
        found.len() - hits
    );
    for (a, b) in missed {
        println!(
            "  missed: {} \"{}\" {} / {} \"{}\" {}",
            a, entries[*a].number, entries[*a].amount, b, entries[*b].number, entries[*b].amount
        );
    }
    println!(
        "The accounting system's check (same supplier record, same number): {} found.",
        system_check(&entries).len()
    );
    let mut series = 0;
    for (i, a) in entries.iter().enumerate() {
        for b in &entries[i + 1..] {
            if a.supplier == b.supplier
                && same_amount(a.amount, b.amount)
                && compare_numbers(&a.number, &b.number) == NumberMatch::OneDigit
                && (a.day - b.day).abs() > 7
            {
                series += 1;
            }
        }
    }
    println!(
        "Pairs a rule without the 7-day window would add (one digit apart, same amount): {series}, nearly all monthly invoices."
    );
}
