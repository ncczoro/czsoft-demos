use cashflow_forecast::{WEEKS, actual, forecast, simulate};
use czai::cli::{self, Args};
use czai::date::Date;

fn billions(x: f64) -> String {
    format!("{:.1}", x / 1e9)
}

fn main() {
    let args = Args::parse();
    let seed = args
        .value("--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    let cash = 8_000e6;
    let (invoices, ..) = simulate(seed);
    let cuts = [
        "2026-09-28",
        "2026-10-26",
        "2026-11-23",
        "2026-12-28",
        "2027-01-25",
        "2027-02-22",
    ];
    let (mut inside, mut total, mut err_median, mut err_naive) = (0, 0, 0.0, 0.0);
    let (mut low_warned, mut low_missed_naive, mut low_weeks) = (0, 0, 0);
    for (k, cut) in cuts.iter().enumerate() {
        let cut_day = Date::parse(cut).unwrap().days();
        let f = forecast(&invoices, cut_day, cash, k as u64 + 1);
        let real = actual(&invoices, cut_day, cash);
        for w in 0..WEEKS {
            let q = f.weeks[w].1;
            inside += usize::from(q[0] <= real[w] && real[w] <= q[2]);
            total += 1;
            err_median += (q[1] - real[w]).abs();
            err_naive += (f.on_due_date[w] - real[w]).abs();
            if real[w] < 0.0 {
                low_weeks += 1;
                low_warned += usize::from(q[0] < 0.0);
                low_missed_naive += usize::from(f.on_due_date[w] >= 0.0);
            }
        }
        if *cut == "2026-12-28" {
            let rows: Vec<Vec<String>> = (0..WEEKS)
                .map(|w| {
                    let (end, q) = f.weeks[w];
                    vec![
                        Date::from_days(end).to_string(),
                        billions(q[0]),
                        billions(q[1]),
                        billions(q[2]),
                        billions(f.on_due_date[w]),
                        billions(real[w]),
                    ]
                })
                .collect();
            println!(
                "Forecast from {cut} with 8.0 billion đ in the bank (billion đ at each week's end; Tết is 2027-02-06):\n"
            );
            println!(
                "{}",
                cli::table(
                    &[
                        "Week ending",
                        "10%",
                        "50%",
                        "90%",
                        "Due-date sheet",
                        "Actual"
                    ],
                    &rows
                )
            );
        }
    }
    println!("\nSix forecasts, {total} week-ends in all (seed {seed}):");
    println!(
        "  actual cash inside the 10–90% range: {inside} of {total} ({:.0}%)",
        100.0 * inside as f64 / total as f64
    );
    println!(
        "  average miss: median {} vs due-date sheet {} billion đ",
        billions(err_median / total as f64),
        billions(err_naive / total as f64)
    );
    println!(
        "  weeks that really ended below zero: {low_weeks}; 10% line below zero in advance: {low_warned}; due-date sheet said positive: {low_missed_naive}"
    );
}
