use czai::cli::Args;
use log_triage::{
    Alert, DAYS, Drain, HOURS, INCIDENTS, alerts_at, grouping_accuracy, hourly, naive_alerts_at,
    week,
};

fn clock(hour: usize) -> String {
    format!("day {} {:02}:00", hour / 24 + 1, hour % 24)
}

fn main() {
    let args = Args::parse();
    let seed = args
        .value("--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    let started = std::time::Instant::now();
    let lines = week(seed);
    let mut drain = Drain::new(0.5);
    let groups: Vec<usize> = lines.iter().map(|l| drain.add(&l.text)).collect();
    let kinds: Vec<usize> = lines.iter().map(|l| l.kind).collect();
    let hours: Vec<usize> = lines.iter().map(|l| l.hour).collect();
    println!(
        "{} lines over {DAYS} days → {} templates in {:.1} s; grouping accuracy {}",
        lines.len(),
        drain.templates.len(),
        started.elapsed().as_secs_f64(),
        czai::cli::percent(grouping_accuracy(&kinds, &groups))
    );
    let mut order: Vec<usize> = (0..drain.templates.len()).collect();
    order.sort_by_key(|t| std::cmp::Reverse(drain.counts[*t]));
    println!("\nMost frequent templates:");
    for t in order.iter().take(8) {
        println!("  {:>7}  {}", drain.counts[*t], drain.template(*t));
    }
    let counts = hourly(&groups, &hours, drain.templates.len());
    let kind_of = |t: usize| {
        kinds[groups
            .iter()
            .position(|g| *g == t)
            .expect("template has lines")]
    };
    let planted = |t: usize, h: usize| {
        INCIDENTS
            .iter()
            .any(|(k, from, to, _)| *k == kind_of(t) && (*from..=*to).contains(&h))
    };
    // Check every hour from day 4, when three earlier days exist for the same hour.
    let (mut found, mut false_alarms) = (std::collections::HashSet::new(), Vec::new());
    println!("\nAlerts (days 4–7):");
    for h in 3 * 24..HOURS {
        for a in alerts_at(&counts, h) {
            let line = match &a {
                Alert::New {
                    template, count, ..
                } => format!("NEW    {count:>4} lines  {}", drain.template(*template)),
                Alert::Spike {
                    template,
                    count,
                    usual,
                    ..
                } => {
                    format!(
                        "SPIKE  {count:>4} lines (usual {usual:.0})  {}",
                        drain.template(*template)
                    )
                }
            };
            println!("  {}  {line}", clock(h));
            if planted(a.template(), a.hour()) {
                found.insert(kind_of(a.template()));
            } else {
                false_alarms.push(a);
            }
        }
    }
    let mut naive_false = 0;
    let mut naive_found = std::collections::HashSet::new();
    for h in 3 * 24..HOURS {
        for t in naive_alerts_at(&counts, h) {
            if planted(t, h) {
                naive_found.insert(kind_of(t));
            } else {
                naive_false += 1;
            }
        }
    }
    println!(
        "\nPlanted incidents found: {} of {}; other alerts: {} (over {} template-hours).",
        found.len(),
        INCIDENTS.len(),
        false_alarms.len(),
        (HOURS - 72) * drain.templates.len()
    );
    println!(
        "Simple rule (3× the template's average hour): found {} of {}, other alerts: {naive_false}.",
        naive_found.len(),
        INCIDENTS.len()
    );
}
