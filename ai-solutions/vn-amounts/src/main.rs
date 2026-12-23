//! Writes amounts in words, reads them back, reads chat shorthand, and checks generated invoices.

use czai::cli;
use czai::ml::Rng;
use czai::text::group_thousands;
use std::collections::BTreeMap;
use std::time::Instant;
use vn_amounts::{Mistake, amounts_in, chat_cases, check_invoice, in_words, invoices, read_words};

fn main() {
    for n in [
        105u64,
        1_005,
        21_000,
        1_000_050,
        12_650_000,
        2_000_500_000_000,
    ] {
        println!("{:>20}  {}", group_thousands(n as i64), in_words(n));
    }
    println!();

    // Every amount up to a million, then a million random ones of up to 15 digits (999 nghìn tỷ):
    // reading works in 64-bit floating point, exact for whole numbers below 2^53.
    let started = Instant::now();
    let mut wrong = Vec::new();
    let mut rng = Rng::new(48);
    let random = (0..1_000_000).map(|_| {
        let digits = rng.range(1, 16) as u32;
        rng.next_u64() % 10u64.pow(digits)
    });
    let mut count = 0;
    for n in (0..=1_000_000u64).chain(random.collect::<Vec<_>>()) {
        count += 1;
        if read_words(&in_words(n)) != Ok(n) {
            wrong.push(n);
        }
    }
    println!(
        "Written in words and read back: {count} amounts, {} wrong, {:.1} s.\n",
        wrong.len(),
        started.elapsed().as_secs_f64()
    );

    // Hand-written chat messages.
    for (name, seen) in [
        ("used while writing the parser", true),
        ("written after it, run once", false),
    ] {
        let cases = chat_cases(seen);
        let mut right = 0;
        let mut misses = Vec::new();
        for (text, expected) in &cases {
            let found = amounts_in(text);
            if found.len() == 1 && found[0].value == *expected {
                right += 1;
            } else {
                misses.push(vec![
                    text.clone(),
                    group_thousands(*expected as i64),
                    found
                        .iter()
                        .map(|f| group_thousands(f.value as i64))
                        .collect::<Vec<_>>()
                        .join(", "),
                ]);
            }
        }
        println!(
            "Chat messages {name}: {right} of {} read right.",
            cases.len()
        );
        if !misses.is_empty() {
            println!("{}", cli::table(&["Message", "Means", "Read as"], &misses));
        }
    }
    println!();

    // Invoices with mistakes planted in the words or the digits.
    let set = invoices(2_000, 2026);
    let mut by: BTreeMap<Option<Mistake>, (usize, usize)> = BTreeMap::new();
    let mut example = None;
    for inv in &set {
        let flagged = check_invoice(inv.amount, &inv.words);
        let e = by.entry(inv.mistake).or_default();
        e.0 += 1;
        e.1 += usize::from(flagged.is_err());
        if example.is_none()
            && let (Some(_), Err(why)) = (inv.mistake, &flagged)
        {
            example = Some(format!(
                "{} — {}: {why}",
                group_thousands(inv.amount as i64),
                inv.words
            ));
        }
    }
    let rows: Vec<Vec<String>> = by
        .iter()
        .map(|(m, (n, flagged))| {
            vec![
                m.map_or("no mistake", |m| m.label()).to_string(),
                n.to_string(),
                format!("{flagged} ({})", cli::percent(*flagged as f64 / *n as f64)),
            ]
        })
        .collect();
    println!("{}", cli::table(&["Invoice", "Count", "Flagged"], &rows));
    if let Some(e) = example {
        println!("For example: {e}");
    }
}
