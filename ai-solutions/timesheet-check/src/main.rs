use czai::cli::{self, Args};
use std::collections::BTreeMap;
use timesheet_check::{Rule, check, generate, october};

fn main() {
    let args = Args::parse();
    let seed = args
        .value("--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    let wage = 30_000.0; // đồng per hour, an example
    let (shifts, before, planted) = generate(seed);
    let r = check(&shifts, &october(), &before);
    println!(
        "{} shifts for 30 people in October 2026 (seed {seed})\n",
        shifts.len()
    );
    let mut by_rule: BTreeMap<Rule, Vec<String>> = BTreeMap::new();
    for b in &r.breaches {
        by_rule.entry(b.rule).or_default().push(format!(
            "person {} on {} ({})",
            b.person,
            october().first.add_days(b.day),
            b.detail
        ));
    }
    for (rule, list) in &by_rule {
        println!("{}: {}", rule.describe(), list.join("; "));
    }
    let found = planted
        .iter()
        .filter(|p| r.breaches.iter().any(|b| b.person == p.0 && b.rule == p.1))
        .count();
    let other = r
        .breaches
        .iter()
        .filter(|b| !planted.iter().any(|p| p.0 == b.person && p.1 == b.rule))
        .count();
    println!(
        "\nPlanted breaches found: {found}/{}; other breaches: {other}",
        planted.len()
    );
    let mut rows = Vec::new();
    let (mut total, mut total_short) = (0.0, 0.0);
    for (person, (m, paid, short)) in &r.pay {
        total += paid;
        total_short += short;
        if [2, 5, 18].contains(person) {
            rows.push(vec![
                format!("person {person}"),
                format!("{:.1}", (m.normal_day + m.normal_night) as f64 / 60.0),
                format!("{:.1}", m.normal_night as f64 / 60.0),
                format!("{:.1}", m.ot() as f64 / 60.0),
                czai::text::format_vnd((paid * wage).round() as i64),
                czai::text::format_vnd(((paid - short) * wage).round() as i64),
            ]);
        }
    }
    println!(
        "\n{}",
        cli::table(
            &[
                "",
                "Normal h",
                "of which night",
                "Overtime h",
                "Pay",
                "Shortcut underpays"
            ],
            &rows
        )
    );
    println!(
        "\nAll 30 people at {} an hour: {} by the rules; the shortcut (all overtime at 150%, no night premium) pays {} less.",
        czai::text::format_vnd(wage as i64),
        czai::text::format_vnd((total * wage).round() as i64),
        czai::text::format_vnd(((total - total_short) * wage).round() as i64)
    );
}
