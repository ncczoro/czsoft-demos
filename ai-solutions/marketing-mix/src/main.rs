use czai::cli::{self, Args};
use czai::ml::Rng;
use czai::stats::mean;
use marketing_mix::{
    CHANNELS, Curve, Data, contribution, fit, generate, inseparable, interval, plain, reallocate,
    steady, uncertainty,
};

fn weekly(data: &Data) -> [f64; 4] {
    std::array::from_fn(|c| mean(&data.spend.iter().map(|s| s[c]).collect::<Vec<_>>()))
}

fn show(seed: u64, together: bool) {
    let (data, truth) = generate(seed, together);
    let curves = fit(&data, None, 6);
    let draws = uncertainty(&data, &curves, 60, &mut Rng::new(seed));
    let now = weekly(&data);
    let plan = reallocate(&curves, now);
    let total: f64 = data.sales.iter().sum();
    let rows: Vec<Vec<String>> = (0..4)
        .map(|c| {
            let share = |x: &Curve| 100.0 * contribution(x, &data, c) / total;
            let (low, high) = interval(&draws.iter().map(|d| share(&d[c])).collect::<Vec<_>>());
            let spent: f64 = data.spend.iter().map(|s| s[c]).sum();
            vec![
                CHANNELS[c].into(),
                format!("{:.1}", now[c]),
                format!("{:.1}% ({low:.1} to {high:.1})", share(&curves[c])),
                format!("{:.1}%", share(&truth[c])),
                format!("{:.1}", contribution(&curves[c], &data, c) / spent),
                format!("{:.1}", plan[c]),
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &[
                "Channel",
                "Spend a week",
                "Share of sales (80% sure)",
                "Truth",
                "Sales per unit spent",
                "Suggested spend"
            ],
            &rows
        )
    );
    for (a, b, r) in inseparable(&data) {
        println!(
            "{} and {} run at the same time (correlation {r:.2}): their effects cannot be told apart. Run one without the other in some regions first.",
            CHANNELS[a], CHANNELS[b]
        );
    }
}

fn eval() {
    let seeds: Vec<u64> = (0..24).collect();
    let mut off = [0.0f64; 2];
    let (mut inside, mut cells) = (0, 0);
    let mut gains = [0.0f64; 4];
    for &seed in &seeds {
        let (data, truth) = generate(seed, false);
        let total: f64 = data.sales.iter().sum();
        let curves = fit(&data, None, 6);
        let easy = plain(&data).expect("enough weeks");
        let draws = uncertainty(&data, &curves, 40, &mut Rng::new(seed));
        for c in 0..4 {
            let real = contribution(&truth[c], &data, c);
            off[0] += (easy[c] - real).abs() / total * 100.0;
            off[1] += (contribution(&curves[c], &data, c) - real).abs() / total * 100.0;
            let (low, high) = interval(
                &draws
                    .iter()
                    .map(|d| contribution(&d[c], &data, c))
                    .collect::<Vec<_>>(),
            );
            inside += usize::from(low <= real && real <= high);
            cells += 1;
        }
        let now = weekly(&data);
        let real = |plan: &[f64; 4]| (0..4).map(|c| steady(&truth[c], plan[c])).sum::<f64>();
        // The plain comparison believes every channel is a straight line.
        let spent: Vec<f64> = (0..4)
            .map(|c| data.spend.iter().map(|s| s[c]).sum())
            .collect();
        let lines: [Curve; 4] = std::array::from_fn(|c| Curve {
            decay: 0.0,
            half: 1e7,
            top: easy[c].max(0.0) / spent[c] * 1e7,
        });
        for (g, plan) in gains.iter_mut().zip([
            now,
            reallocate(&lines, now),
            reallocate(&curves, now),
            reallocate(&truth, now),
        ]) {
            *g += (real(&plan) / real(&now) - 1.0) * 100.0 / seeds.len() as f64;
        }
    }
    let cells_f = cells as f64;
    let rows = vec![
        vec![
            "Plain comparison".into(),
            format!("{:.1} points", off[0] / cells_f),
            "-".into(),
            format!("{:+.1}%", gains[1]),
        ],
        vec![
            "This demo".into(),
            format!("{:.1} points", off[1] / cells_f),
            format!("{inside} of {cells}"),
            format!("{:+.1}%", gains[2]),
        ],
        vec![
            "The truth known".into(),
            "0".into(),
            "-".into(),
            format!("{:+.1}%", gains[3]),
        ],
    ];
    println!(
        "{}",
        cli::table(
            &[
                "Method",
                "Channel's share of sales off by",
                "Truth inside the 80% interval",
                "Advertising sales after moving the budget"
            ],
            &rows
        )
    );
    println!(
        "\n{} generated businesses, three years each, same total budget, at most 30% change per channel",
        seeds.len()
    );
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    show(
        args.value("--seed")
            .and_then(|s| s.parse().ok())
            .unwrap_or(3),
        false,
    );
    println!("\nThe same business, but outdoor posters go up only while TV runs:");
    show(3, true);
}
