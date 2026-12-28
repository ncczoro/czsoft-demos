use czai::cli::{self, Args};
use czai::ml::auc;
use czai::stats::mean;
use fraud_review::{
    History, Model, Scored, TRAIN, View, average_precision, card_precision, simulate, test_week,
};

struct Result {
    auc: f64,
    ap: f64,
    precision: f64,
    found: usize,
    value: f64,
}

fn measure(h: &History, week: &[Vec<Scored>]) -> Result {
    let flat: Vec<&Scored> = week.iter().flatten().collect();
    let scores: Vec<f64> = flat.iter().map(|s| s.score).collect();
    let labels: Vec<bool> = flat.iter().map(|s| h.payments()[s.index].fraud).collect();
    let (precision, found, value) = card_precision(h, week, 100);
    Result {
        auc: auc(&scores, &labels),
        ap: average_precision(&scores, &labels),
        precision,
        found,
        value,
    }
}

fn eval() {
    let seeds = 5;
    let mut rows: Vec<Vec<Result>> = (0..4).map(|_| Vec::new()).collect();
    let (mut payments, mut frauds, mut most) = (0, 0, Vec::new());
    for seed in 0..seeds {
        let h = History::new(simulate(seed + 1));
        payments += h.payments().len();
        frauds += h.payments().iter().filter(|p| p.fraud).count();
        let largest = test_week(&h, TRAIN, |i| h.payments()[i].amount);
        let perfect = test_week(&h, TRAIN, |i| f64::from(u8::from(h.payments()[i].fraud)));
        most.push(card_precision(&h, &perfect, 100).0);
        rows[0].push(measure(&h, &largest));
        for (at, view) in [(1, View::Handbook), (2, View::Habits)] {
            let model = Model::train(&h, TRAIN, view);
            rows[at].push(measure(&h, &test_week(&h, TRAIN, |i| model.score(&h, i))));
        }
        rows[3].push(measure(&h, &perfect));
    }
    let names = [
        "Largest payments first",
        "Logistic regression, columns of the handbook",
        "This demo, with habits",
        "Perfect knowledge",
    ];
    let table: Vec<Vec<String>> = names
        .iter()
        .zip(&rows)
        .map(|(name, r)| {
            let avg = |f: fn(&Result) -> f64| mean(&r.iter().map(f).collect::<Vec<_>>());
            vec![
                name.to_string(),
                format!("{:.3}", avg(|r| r.auc)),
                format!("{:.3}", avg(|r| r.ap)),
                format!("{:.1}", avg(|r| r.precision) * 100.0),
                format!("{:.0}", avg(|r| r.found as f64)),
                czai::text::commas(avg(|r| r.value) as i64),
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &[
                "Order of review",
                "AUC",
                "Average precision",
                "Misused cards among 100 reviewed a day",
                "Found in a week",
                "Fraud on them"
            ],
            &table
        )
    );
    println!(
        "\n{seeds} simulated banks, {payments} payments, {:.2}% fraud",
        100.0 * frauds as f64 / payments as f64
    );
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    let h = History::new(simulate(1));
    let model = Model::train(&h, TRAIN, View::Habits);
    let week = test_week(&h, TRAIN, |i| model.score(&h, i));
    let mut day: Vec<&Scored> = week[0].iter().collect();
    day.sort_by(|a, b| b.score.total_cmp(&a.score));
    println!("{} payments today. The first to look at:\n", day.len());
    let rows: Vec<Vec<String>> = day
        .iter()
        .take(
            args.value("--top")
                .and_then(|n| n.parse().ok())
                .unwrap_or(12),
        )
        .map(|s| {
            let p = &h.payments()[s.index];
            vec![
                format!("card {}", p.customer),
                format!("{:.2}", p.amount),
                format!("{:.0}%", s.score * 100.0),
                model.reasons(&h, s.index).join(", "),
                if p.fraud { "fraud" } else { "honest" }.into(),
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(&["Card", "Sum", "Score", "Why", "In truth"], &rows)
    );
}
