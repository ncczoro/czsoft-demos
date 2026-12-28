use czai::cli::{self, Args};
use czai::stats::mean;
use price_elasticity::{Advice, Elasticity, Shop, advise, careful, naive, pooled, profit};

/// What the advice does to profit in the generated world, where the truth is known.
fn effect(shop: &Shop, estimates: &[Option<Elasticity>], sure: bool) -> (usize, usize, f64) {
    let (mut changed, mut lost, mut before, mut after) = (0, 0, 0.0, 0.0);
    for ((p, e), weeks) in shop.products.iter().zip(estimates).zip(&shop.weeks) {
        let units = mean(
            &weeks[weeks.len() - 12..]
                .iter()
                .map(|w| w.units)
                .collect::<Vec<_>>(),
        );
        let now = p.price - p.cost;
        before += now * units;
        // Without the uncertainty check, every estimate is taken at its word.
        let e = e.map(|e| {
            if sure {
                e
            } else {
                Elasticity { error: 0.0, ..e }
            }
        });
        let real = match e.map(|e| advise(p, e)) {
            Some(Advice::Change { price, .. }) => {
                changed += 1;
                let real = profit(p, p.true_elasticity, price);
                lost += usize::from(real < now);
                real
            }
            _ => now,
        };
        after += real * units;
    }
    (changed, lost, after / before - 1.0)
}

fn eval() {
    let seeds = 20;
    let names = [
        "Sales against price",
        "With season, promotions, stock",
        "And shared within the category",
        "And only if sure",
        "The truth known",
    ];
    let mut sums = vec![[0.0f64; 4]; names.len()];
    for seed in 0..seeds {
        let shop = Shop::generate(seed);
        let simple: Vec<_> = shop.weeks.iter().map(|w| naive(w)).collect();
        let own: Vec<_> = (0..shop.products.len())
            .map(|p| careful(&shop, p))
            .collect();
        let shared = pooled(&shop);
        let truth: Vec<_> = shop
            .products
            .iter()
            .map(|p| {
                Some(Elasticity {
                    value: p.true_elasticity,
                    error: 0.0,
                })
            })
            .collect();
        for (i, (e, sure)) in [
            (&simple, false),
            (&own, false),
            (&shared, false),
            (&shared, true),
            (&truth, true),
        ]
        .into_iter()
        .enumerate()
        {
            let off: Vec<f64> = e
                .iter()
                .zip(&shop.products)
                .filter_map(|(e, p)| Some((e.as_ref()?.value - p.true_elasticity).abs()))
                .collect();
            let (changed, lost, gain) = effect(&shop, e, sure);
            for (s, x) in sums[i]
                .iter_mut()
                .zip([mean(&off), changed as f64, lost as f64, gain])
            {
                *s += x / seeds as f64;
            }
        }
    }
    let rows: Vec<Vec<String>> = names
        .iter()
        .zip(&sums)
        .map(|(n, s)| {
            vec![
                n.to_string(),
                format!("{:.2}", s[0]),
                format!("{:.1}", s[1]),
                format!("{:.1}", s[2]),
                format!("{:+.1}%", s[3] * 100.0),
            ]
        })
        .collect();
    println!(
        "{}\nAverages over {seeds} generated shops of 40 products, two years each",
        cli::table(
            &[
                "Method",
                "Elasticity off by",
                "Prices changed",
                "Of those, losing",
                "Profit"
            ],
            &rows
        )
    );
}

fn main() {
    let args = Args::parse();
    if args.flag("--eval") {
        return eval();
    }
    let shop = Shop::generate(
        args.value("--seed")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1),
    );
    let rows: Vec<Vec<String>> = shop
        .products
        .iter()
        .zip(pooled(&shop))
        .zip(&shop.weeks)
        .take(14)
        .filter_map(|((p, e), weeks)| {
            let e = e?;
            let (price, note) = match advise(p, e) {
                Advice::Change { price, gain, worst } => (
                    format!("{price:.2}"),
                    format!(
                        "profit {:+.1}%, at worst {:+.1}%",
                        gain * 100.0,
                        worst * 100.0
                    ),
                ),
                Advice::Keep(why) => ("keep".into(), why.into()),
            };
            Some(vec![
                p.name.clone(),
                format!("{:.2}", p.price),
                format!("{:.2}", p.cost),
                naive(weeks).map_or("-".into(), |n| format!("{:.1}", n.value)),
                format!("{:.1} ± {:.1}", e.value, 1.28 * e.error),
                format!("{:.1}", p.true_elasticity),
                price,
                note,
            ])
        })
        .collect();
    println!(
        "{}",
        cli::table(
            &[
                "Product",
                "Price",
                "Cost",
                "Shortcut",
                "Elasticity",
                "Truth",
                "Suggested",
                "Why"
            ],
            &rows
        )
    );
}
