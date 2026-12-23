use cod_risk::{Model, Order, evaluate, generate, hidden_refusal_chance};
use czai::cli::{self, Args};
use czai::text::format_vnd;

fn main() {
    let args = Args::parse();
    let seed = args
        .value("--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    for (label, max_value) in [
        ("Orders of 90,000–2,500,000 đ", 2_500_000),
        ("Orders of 90,000–400,000 đ", 400_000),
    ] {
        println!("== {label} ==");
        run(&generate(20_000, max_value, seed), seed);
        println!();
    }
}

fn run(data: &[(Order, bool)], seed: u64) {
    let (train, test) = data.split_at(14_000);
    let model = Model::fit(train);
    let refused = test.iter().filter(|(_, r)| *r).count();
    let scores: Vec<f64> = test.iter().map(|(o, _)| model.chance(o)).collect();
    let labels: Vec<bool> = test.iter().map(|(_, r)| *r).collect();
    let hidden: Vec<f64> = test.iter().map(|(o, _)| hidden_refusal_chance(o)).collect();
    println!(
        "{} past orders to learn from, {} new orders to decide ({} would be refused, {:.1}%), seed {seed}",
        train.len(),
        test.len(),
        refused,
        100.0 * refused as f64 / test.len() as f64
    );
    println!(
        "AUC: model {:.3}, the hidden rule itself {:.3} (the best any model could do)\n",
        czai::ml::auc(&scores, &labels),
        czai::ml::auc(&hidden, &labels)
    );
    type Policy<'a> = (&'a str, Box<dyn Fn(&Order) -> bool + 'a>);
    let policies: Vec<Policy> = vec![
        ("Ship everything COD", Box::new(|_| false)),
        (
            "Deposit from every new customer",
            Box::new(|o| o.past_orders == 0),
        ),
        (
            "Deposit when the model says it pays",
            Box::new(|o| model.ask_deposit(o)),
        ),
        (
            "Deposit from exactly those who would refuse (impossible)",
            Box::new(|_| false),
        ),
    ];
    let mut rows = Vec::new();
    for (i, (name, ask)) in policies.iter().enumerate() {
        let (profit, shipped, asked) = if i == 3 {
            let mut p = 0.0;
            for (o, r) in test {
                p += cod_risk::COSTS.outcome(o, *r, *r);
            }
            (p, 0, 0)
        } else {
            evaluate(test, ask)
        };
        rows.push(vec![
            name.to_string(),
            format_vnd((profit / 1_000_000.0).round() as i64 * 1_000_000),
            shipped.to_string(),
            asked.to_string(),
        ]);
    }
    println!(
        "{}",
        cli::table(
            &[
                "Policy",
                "Profit on 6,000 orders",
                "Refused parcels shipped",
                "Honest customers asked to pay first"
            ],
            &rows
        )
    );
    println!("\nThree risky orders and why:");
    let mut risky: Vec<(f64, &Order)> = test.iter().map(|(o, _)| (model.chance(o), o)).collect();
    risky.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (p, o) in risky.iter().step_by(120).take(3) {
        println!(
            "  {:.0}% refusal chance, {}: {}",
            p * 100.0,
            format_vnd(o.value),
            model.reasons(o).join(", ")
        );
    }
}
