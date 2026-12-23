use customer_segments::{generate, purity, segment};
use czai::cli::{self, Args};

fn main() {
    let args = Args::parse();
    let n: usize = args
        .value("--customers")
        .and_then(|v| v.parse().ok())
        .unwrap_or(5000);
    let customers = generate(n, 2026);
    let seg = segment(&customers, 1);
    let tried: Vec<String> = seg
        .silhouettes
        .iter()
        .map(|(k, s)| format!("k={k}: {s:.2}"))
        .collect();
    println!(
        "{n} generated customers. Silhouette: {} → {} segments.\n",
        tried.join(", "),
        seg.k
    );
    let rows: Vec<Vec<String>> = seg
        .segments
        .iter()
        .map(|s| {
            vec![
                s.name.to_string(),
                s.members.len().to_string(),
                cli::percent(s.members.len() as f64 / n as f64),
                cli::percent(s.revenue_share),
                format!("{:.0}", s.median_recency),
                format!("{:.0}", s.median_orders),
                czai::text::format_vnd((s.median_spend * 1000.0) as i64),
                s.action.to_string(),
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &[
                "Segment",
                "Customers",
                "Share",
                "Revenue",
                "Days since order",
                "Orders/yr",
                "Spend/yr",
                "Action"
            ],
            &rows
        )
    );
    println!(
        "\nPurity against the five personas the data was generated from: {}",
        cli::percent(purity(&seg, &customers))
    );
}
