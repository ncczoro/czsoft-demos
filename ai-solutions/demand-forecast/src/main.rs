use czai::cli;
use czai::date::Date;
use demand_forecast::{
    days_from_tet, generate, last_week, last_year, mape, split, weekly_only, weekly_with_tet,
};

fn main() {
    let data = generate(Date::new(2026, 12, 23).expect("date"), 2026);
    for (label, from, to) in [
        ("Around Tết 2026 (17 February)", "2026-01-20", "2026-03-10"),
        ("June–July 2026", "2026-06-01", "2026-07-31"),
    ] {
        let (history, test) = split(
            &data,
            Date::parse(from).expect("date"),
            Date::parse(to).expect("date"),
        );
        let dates: Vec<Date> = test.iter().map(|t| t.date).collect();
        let actual: Vec<f64> = test.iter().map(|t| t.units).collect();
        let methods: [(&str, Vec<f64>); 4] = [
            ("Same weekday last week", last_week(&history, &dates)),
            ("Same weekday last year", last_year(&history, &dates)),
            ("Trend × weekday", weekly_only(&history, &dates)),
            (
                "Trend × weekday × Tết calendar",
                weekly_with_tet(&history, &dates),
            ),
        ];
        let total: f64 = actual.iter().sum();
        let rows: Vec<Vec<String>> = methods
            .iter()
            .map(|(name, f)| {
                let sum: f64 = f.iter().sum();
                vec![
                    name.to_string(),
                    cli::percent(mape(&actual, f)),
                    format!("{:+.1}%", 100.0 * (sum - total) / total),
                ]
            })
            .collect();
        println!(
            "{label}: forecast made on {} for {} days ahead\n{}\n",
            history.last().expect("history").date,
            dates.len(),
            cli::table(
                &["Method", "Daily error (MAPE)", "Total units error"],
                &rows
            )
        );
        if from.starts_with("2026-01") {
            let tet_forecast = &methods[3].1;
            let year = &methods[1].1;
            let rows: Vec<Vec<String>> = test
                .iter()
                .zip(tet_forecast.iter().zip(year))
                .filter(|(t, _)| days_from_tet(t.date).is_some_and(|k| (-6..=5).contains(&k)))
                .map(|(t, (f, y))| {
                    vec![
                        t.date.to_string(),
                        format!("{:+}", days_from_tet(t.date).unwrap_or(0)),
                        format!("{:.0}", t.units),
                        format!("{f:.0}"),
                        format!("{y:.0}"),
                    ]
                })
                .collect();
            println!(
                "Days around Tết:\n{}\n",
                cli::table(
                    &[
                        "Date",
                        "Day vs Tết",
                        "Actual",
                        "With Tết calendar",
                        "Last year"
                    ],
                    &rows
                )
            );
        }
    }
}
