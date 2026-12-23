use churn_risk::{RECENT, WORRY, assess, early, false_alarms, generate, gone_quiet, score, today};
use czai::cli;
use czai::text::format_vnd;

fn main() {
    let customers = generate(5000, 2026);
    let t = today();
    let quiet = gone_quiet(&customers, t);
    println!(
        "{} regular customers (3+ orders, generated). {} went quiet in the last {RECENT} days (as of {t}):\n",
        customers.len(),
        quiet.len()
    );
    let rows: Vec<Vec<String>> = quiet
        .iter()
        .take(10)
        .map(|q| {
            vec![
                q.id.clone(),
                format!("every {:.0} days", q.usual_gap),
                format!(
                    "{} days ({:.1}×)",
                    q.days_silent,
                    q.days_silent as f64 / q.usual_gap
                ),
                format!("{:.2}%", q.chance_if_active * 100.0),
                format_vnd(q.yearly_value.round() as i64),
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &[
                "Customer",
                "Usually buys",
                "Silent for",
                "Chance if still active",
                "Yearly value"
            ],
            &rows
        )
    );
    let at_risk: f64 = quiet.iter().map(|q| q.yearly_value).sum();
    println!(
        "\nYearly spend of these customers: {}",
        format_vnd(at_risk.round() as i64)
    );

    let (p, r, n) = score(&customers, |c| {
        assess(c, t).is_some_and(|q| q.chance_if_active < WORRY)
    });
    let (p90, r90, n90) = score(&customers, |c| {
        c.orders.last().is_some_and(|o| o.0.until(t) > 90)
    });
    let (p60, r60, n60) = score(&customers, |c| {
        c.orders.last().is_some_and(|o| o.0.until(t) > 60)
    });
    let rows = vec![
        vec![
            "Own rhythm (chance < 2%)".to_string(),
            n.to_string(),
            cli::percent(p),
            cli::percent(r),
        ],
        vec![
            "No order in 60 days".to_string(),
            n60.to_string(),
            cli::percent(p60),
            cli::percent(r60),
        ],
        vec![
            "No order in 90 days".to_string(),
            n90.to_string(),
            cli::percent(p90),
            cli::percent(r90),
        ],
    ];
    println!(
        "\nAgainst who really stopped buying:\n{}",
        cli::table(&["Rule", "Flagged", "Precision", "Recall"], &rows)
    );
    let rhythm =
        |c: &churn_risk::Customer| assess(c, t).is_some_and(|q| q.chance_if_active < WORRY);
    let days90 = |c: &churn_risk::Customer| c.orders.last().is_some_and(|o| o.0.until(t) > 90);
    let days60 = |c: &churn_risk::Customer| c.orders.last().is_some_and(|o| o.0.until(t) > 60);
    let rows: Vec<Vec<String>> = [(15, 30), (31, 60), (61, 90)]
        .iter()
        .map(|&(a, b)| {
            let (r, n) = early(&customers, a, b, 15.0, rhythm);
            let (r60, _) = early(&customers, a, b, 15.0, days60);
            let (r90, _) = early(&customers, a, b, 15.0, days90);
            vec![
                format!("{a}-{b} days ago ({n})"),
                cli::percent(r),
                cli::percent(r60),
                cli::percent(r90),
            ]
        })
        .collect();
    println!(
        "\nFrequent buyers (usually every 15 days or less) who stopped… share each rule has flagged:\n{}",
        cli::table(&["Stopped", "Own rhythm", "60 days", "90 days"], &rows)
    );
    let (fa, m) = false_alarms(&customers, 40.0, rhythm);
    let (fa60, _) = false_alarms(&customers, 40.0, days60);
    let (fa90, _) = false_alarms(&customers, 40.0, days90);
    println!(
        "\nSlow buyers (every 40 days or more) still active ({m}): flagged by own rhythm {}, by 60 days {}, by 90 days {}.",
        cli::percent(fa),
        cli::percent(fa60),
        cli::percent(fa90)
    );
}
