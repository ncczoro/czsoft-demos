use campaign_uplift::{Customer, Money, Uplift, average_effect, campaign, result, worth};
use czai::cli::{self, Args};
use czai::ml::Rng;

const MONEY: Money = Money {
    margin: 30.0,
    discount: 8.0,
    message: 0.1,
};

/// Customers mailed, extra orders and extra profit for each way of choosing.
fn compare(train: &[Customer], next: &[Customer]) -> Vec<(&'static str, (usize, f64, f64))> {
    let model = Uplift::fit(train).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });
    let ranked = |score: &dyn Fn(&Customer) -> f64, n: usize| {
        let mut order: Vec<(f64, &Customer)> = next.iter().map(|c| (score(c), c)).collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        result(order.into_iter().take(n).map(|(_, c)| c), &MONEY)
    };
    let expected = |c: &Customer| {
        let without = model.buys_anyway(&c.features);
        worth(&MONEY, without, without + model.uplift(&c.features))
    };
    let n = next.iter().filter(|c| expected(c) > 0.0).count();
    let mut everyone: Vec<f64> = next
        .iter()
        .map(|c| worth(&MONEY, c.truth[0], c.truth[1]))
        .collect();
    everyone.retain(|w| *w > 0.0);
    vec![
        ("everyone", result(next.iter(), &MONEY)),
        (
            "the likeliest buyers, same number",
            ranked(&|c| model.buys_anyway(&c.features), n),
        ),
        ("this demo", ranked(&expected, n)),
        (
            "if the truth were known",
            ranked(&|c| worth(&MONEY, c.truth[0], c.truth[1]), everyone.len()),
        ),
    ]
}

fn main() {
    let args = Args::parse();
    let seeds: Vec<u64> = if args.flag("--eval") {
        (0..10).collect()
    } else {
        vec![1]
    };
    let mut total: Vec<(&str, [f64; 3])> = Vec::new();
    for seed in &seeds {
        let mut rng = Rng::new(*seed);
        let train = campaign(20_000, true, &mut rng);
        if seeds.len() == 1 {
            let (effect, p) = average_effect(&train);
            println!(
                "The test campaign: the offer raised orders by {:.1} points on average (p {p:.4}).",
                effect * 100.0
            );
            let wrong = Uplift::fit(&campaign(20_000, false, &mut rng)).err();
            println!(
                "A campaign where marketing chose the customers is refused: {}.\n",
                wrong.unwrap_or_default()
            );
        }
        let next = campaign(20_000, true, &mut rng);
        for (i, (name, (n, orders, profit))) in compare(&train, &next).into_iter().enumerate() {
            if total.len() <= i {
                total.push((name, [0.0; 3]));
            }
            for (t, x) in total[i].1.iter_mut().zip([n as f64, orders, profit]) {
                *t += x / seeds.len() as f64;
            }
        }
    }
    let rows: Vec<Vec<String>> = total
        .iter()
        .map(|(name, t)| {
            vec![
                name.to_string(),
                format!("{:.0}", t[0]),
                format!("{:+.0}", t[1]),
                format!("{:+.0}", t[2]),
            ]
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &["Offer sent to", "Customers", "Extra orders", "Extra profit"],
            &rows
        )
    );
    println!(
        "\nNext campaign, 20,000 customers, {} run{}: margin {}, discount {}, message {}",
        seeds.len(),
        if seeds.len() == 1 { "" } else { "s" },
        MONEY.margin,
        MONEY.discount,
        MONEY.message
    );
}
