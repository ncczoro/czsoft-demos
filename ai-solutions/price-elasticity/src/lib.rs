//! Learns from past sales how much demand reacts to price, and suggests prices only where the gain
//! holds up across the uncertainty.
//!
//! Comparing sales before and after a price change is the usual method and the usual mistake: prices
//! change in high season, during promotions and when stock runs out. Here each product's sales are
//! explained by its price, its promotions and what the rest of its category did that week, and
//! products with little price history borrow from their category.

use czai::ml::{Ols, Rng};
use czai::stats::mean;

#[derive(Clone, Debug)]
pub struct Product {
    pub name: String,
    pub category: usize,
    pub cost: f64,
    pub price: f64,
    /// Known only because the data is generated.
    pub true_elasticity: f64,
    base: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Week {
    pub price: f64,
    pub units: f64,
    pub promotion: bool,
    /// Ran out during the week, so sales understate demand.
    pub out_of_stock: bool,
}

pub struct Shop {
    pub products: Vec<Product>,
    /// weeks[product][week]
    pub weeks: Vec<Vec<Week>>,
}

pub const CATEGORIES: [(&str, f64); 4] = [
    ("Coffee", -1.4),
    ("Snacks", -2.0),
    ("Household", -2.6),
    ("Toys", -3.2),
];
const WEEKS: usize = 104;

impl Shop {
    pub fn generate(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        // Each category has its own season; toys peak in December.
        let season = |c: usize, w: usize| {
            let year = std::f64::consts::TAU * (w as f64 / 52.0);
            let december = if w % 52 >= 47 {
                [0.1, 0.25, 0.05, 0.9][c]
            } else {
                0.0
            };
            [0.15, 0.10, 0.05, 0.10][c] * (year + c as f64).cos() + december
        };
        let mut products = Vec::new();
        let mut weeks = Vec::new();
        for i in 0..40 {
            let category = i % 4;
            let price = (rng.range(300, 3000) as f64) / 100.0;
            let p = Product {
                name: format!("{} {}", CATEGORIES[category].0, i / 4 + 1),
                category,
                cost: price * (0.45 + 0.25 * rng.f64()),
                price,
                true_elasticity: (CATEGORIES[category].1 + rng.normal(0.0, 0.35)).min(-0.6),
                base: rng.range(60, 600) as f64,
            };
            // A few list price changes a year, more often upwards when demand is high.
            let mut level = 1.0 + rng.normal(0.0, 0.05);
            let changes = rng.range(2, 9) as f64 / WEEKS as f64;
            let mut history = Vec::new();
            for w in 0..WEEKS {
                let busy = season(category, w);
                if rng.chance(changes) {
                    level = (level + 0.12 * (busy + rng.normal(0.0, 0.4))).clamp(0.8, 1.25);
                }
                let promotion = rng.chance(0.06);
                let paid = price * level * if promotion { 0.85 } else { 1.0 };
                let demand = p.base
                    * (paid / price).powf(p.true_elasticity)
                    * (busy
                        + 0.001 * w as f64
                        + if promotion { 0.25 } else { 0.0 }
                        + rng.normal(0.0, 0.18))
                    .exp();
                let out_of_stock = rng.chance(0.05);
                let sold = if out_of_stock {
                    demand * (0.2 + 0.5 * rng.f64())
                } else {
                    demand
                };
                history.push(Week {
                    price: paid,
                    units: sold.round().max(1.0),
                    promotion,
                    out_of_stock,
                });
            }
            products.push(Product {
                price: price * level,
                ..p
            });
            weeks.push(history);
        }
        Shop { products, weeks }
    }
}

/// How demand reacts: a value of -2 means 1% dearer sells 2% less.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elasticity {
    pub value: f64,
    pub error: f64,
}

/// The usual shortcut: sales against price, nothing else considered.
pub fn naive(weeks: &[Week]) -> Option<Elasticity> {
    let rows: Vec<Vec<f64>> = weeks.iter().map(|w| vec![1.0, w.price.ln()]).collect();
    let y: Vec<f64> = weeks.iter().map(|w| w.units.ln()).collect();
    let fit = Ols::fit(&rows, &y)?;
    Some(Elasticity {
        value: fit.coefficients[1],
        error: fit.errors[1],
    })
}

/// One product, with promotions and the rest of its category accounted for.
pub fn careful(shop: &Shop, product: usize) -> Option<Elasticity> {
    let category = shop.products[product].category;
    let peers: Vec<usize> = (0..shop.products.len())
        .filter(|i| *i != product && shop.products[*i].category == category)
        .collect();
    let usual: Vec<f64> = peers
        .iter()
        .map(|p| {
            mean(
                &shop.weeks[*p]
                    .iter()
                    .map(|w| w.units.ln())
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    let (mut rows, mut y) = (Vec::new(), Vec::new());
    for (w, week) in shop.weeks[product].iter().enumerate() {
        if week.out_of_stock {
            continue;
        }
        let others: Vec<f64> = peers
            .iter()
            .zip(&usual)
            .map(|(p, u)| (shop.weeks[*p][w], u))
            .filter(|(o, _)| !o.out_of_stock && !o.promotion)
            .map(|(o, u)| o.units.ln() - u)
            .collect();
        rows.push(vec![
            1.0,
            week.price.ln(),
            f64::from(u8::from(week.promotion)),
            mean(&others),
        ]);
        y.push(week.units.ln());
    }
    let fit = Ols::fit(&rows, &y)?;
    Some(Elasticity {
        value: fit.coefficients[1],
        error: fit.errors[1],
    })
}

/// Pulls uncertain estimates towards their category, certain ones hardly at all.
pub fn pooled(shop: &Shop) -> Vec<Option<Elasticity>> {
    let own: Vec<Option<Elasticity>> = (0..shop.products.len()).map(|p| careful(shop, p)).collect();
    (0..shop.products.len())
        .map(|p| {
            let e = own[p]?;
            let same: Vec<Elasticity> = (0..own.len())
                .filter(|i| shop.products[*i].category == shop.products[p].category)
                .filter_map(|i| own[i])
                .collect();
            let weights: Vec<f64> = same.iter().map(|e| e.error.powi(-2)).collect();
            let total: f64 = weights.iter().sum();
            let centre = same
                .iter()
                .zip(&weights)
                .map(|(e, w)| e.value * w)
                .sum::<f64>()
                / total;
            // How much products of a category really differ, beyond the noise in their estimates.
            let q: f64 = same
                .iter()
                .zip(&weights)
                .map(|(e, w)| w * (e.value - centre).powi(2))
                .sum();
            let c = total - weights.iter().map(|w| w * w).sum::<f64>() / total;
            let between = ((q - (same.len() as f64 - 1.0)) / c).max(0.01);
            let keep = between / (between + e.error.powi(2));
            Some(Elasticity {
                value: centre + keep * (e.value - centre),
                error: (keep * e.error.powi(2) + (1.0 - keep).powi(2) / total).sqrt(),
            })
        })
        .collect()
}

/// Weekly profit at another price, relative to today's units.
pub fn profit(p: &Product, elasticity: f64, price: f64) -> f64 {
    (price - p.cost) * (price / p.price).powf(elasticity)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Advice {
    Change { price: f64, gain: f64, worst: f64 },
    Keep(&'static str),
}

/// The best price within 10% of today's, if the profit rises at both ends of the uncertainty.
pub fn advise(p: &Product, e: Elasticity) -> Advice {
    let now = p.price - p.cost;
    let gain = |elasticity: f64, price: f64| profit(p, elasticity, price) / now - 1.0;
    let best = (-20..=20)
        .map(|step| ending(p.price * (1.0 + f64::from(step) * 0.005)))
        .filter(|x| (x / p.price - 1.0).abs() <= 0.1001 && *x > p.cost * 1.05)
        .max_by(|a, b| gain(e.value, *a).total_cmp(&gain(e.value, *b)));
    let Some(price) = best else {
        return Advice::Keep("no price in range leaves a margin");
    };
    // 80% interval.
    let ends = [e.value - 1.28 * e.error, e.value + 1.28 * e.error];
    let worst = ends
        .iter()
        .map(|x| gain(*x, price))
        .fold(f64::INFINITY, f64::min);
    if gain(e.value, price) < 0.01 {
        Advice::Keep("today's price is close to the best one")
    } else if worst <= 0.0 {
        Advice::Keep("not enough price history to be sure")
    } else {
        Advice::Change {
            price,
            gain: gain(e.value, price),
            worst,
        }
    }
}

/// Prices people expect to see: ending in 9.
fn ending(price: f64) -> f64 {
    ((price * 10.0).round() / 10.0 - 0.01).max(0.09)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(shop: &Shop, estimates: &[Option<Elasticity>]) -> f64 {
        let off: Vec<f64> = estimates
            .iter()
            .zip(&shop.products)
            .filter_map(|(e, p)| Some((e.as_ref()?.value - p.true_elasticity).abs()))
            .collect();
        mean(&off)
    }

    #[test]
    fn sharing_within_the_category_beats_the_shortcut_and_single_products() {
        for seed in 0..10 {
            let shop = Shop::generate(seed);
            let simple: Vec<_> = shop.weeks.iter().map(|w| naive(w)).collect();
            let own: Vec<_> = (0..shop.products.len())
                .map(|p| careful(&shop, p))
                .collect();
            let shared = error(&shop, &pooled(&shop));
            assert!(shared < error(&shop, &own), "seed {seed}");
            assert!(shared < error(&shop, &simple), "seed {seed}");
        }
    }

    #[test]
    fn a_price_never_moved_gives_no_estimate() {
        let flat = vec![
            Week {
                price: 5.0,
                units: 10.0,
                promotion: false,
                out_of_stock: false
            };
            60
        ];
        assert!(naive(&flat).is_none());
    }

    #[test]
    fn advice_stays_within_ten_percent_and_above_cost() {
        let shop = Shop::generate(3);
        for (p, e) in shop.products.iter().zip(pooled(&shop)) {
            if let Advice::Change { price, gain, worst } = advise(p, e.unwrap()) {
                assert!((price / p.price - 1.0).abs() < 0.101 && price > p.cost);
                assert!(gain >= worst && worst > 0.0);
            }
        }
    }

    #[test]
    fn a_wide_uncertainty_means_no_change() {
        let p = Product {
            name: "x".into(),
            category: 0,
            cost: 6.0,
            price: 10.0,
            true_elasticity: -2.0,
            base: 1.0,
        };
        assert!(
            matches!(advise(&p, Elasticity { value: -1.2, error: 0.05 }), Advice::Change { price, .. } if price > 10.0)
        );
        assert!(matches!(
            advise(
                &p,
                Elasticity {
                    value: -1.8,
                    error: 1.5
                }
            ),
            Advice::Keep(_)
        ));
        // With this margin, -2.5 is exactly where 10.00 is the best price.
        assert!(matches!(
            advise(
                &p,
                Elasticity {
                    value: -2.5,
                    error: 0.05
                }
            ),
            Advice::Keep(_)
        ));
    }
}
