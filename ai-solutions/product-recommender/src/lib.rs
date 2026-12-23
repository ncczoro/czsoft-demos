//! "Frequently bought together" and "you may also need", from order baskets alone.
//!
//! Pairs are ranked by lift (how much more often two products share a basket than chance), with a
//! minimum count so rare coincidences do not surface. Per-customer suggestions use item-to-item cosine
//! similarity over customers. Both are compared with the honest baseline: best-sellers.

use czai::ml::Rng;
use std::collections::{HashMap, HashSet};

pub const PRODUCTS: &[&str] = &[
    "Cà phê rang xay 500g",
    "Sữa đặc 380g",
    "Phin pha cà phê",
    "Gạo thơm 5kg",
    "Nước mắm 500ml",
    "Dầu ăn 1L",
    "Mì gói (thùng)",
    "Trứng gà (vỉ 10)",
    "Giấy A4 (ram)",
    "Mực máy in",
    "Bút bi (hộp)",
    "Bột giặt 3kg",
    "Nước xả vải 1,8L",
    "Nước rửa chén 750ml",
    "Khăn giấy (lốc)",
    "Tã em bé (gói)",
    "Khăn ướt em bé",
    "Sữa bột 900g",
    "Bánh quy hộp",
    "Trà xanh (lốc 6)",
    "Đường 1kg",
    "Bột ngọt 400g",
    "Hạt nêm 400g",
    "Nước tương 500ml",
];

/// Products bought for the same purpose (hidden from the methods).
const BUNDLES: &[&[usize]] = &[
    &[0, 1, 2],
    &[3, 4, 5],
    &[6, 7],
    &[8, 9, 10],
    &[11, 12],
    &[13, 14],
    &[15, 16, 17],
    &[20, 21, 22, 23],
];

/// Popularity weights: everyday items sell far more.
const POPULAR: &[f64] = &[
    3.0, 3.0, 0.6, 4.0, 3.0, 3.0, 5.0, 5.0, 1.0, 0.5, 0.8, 2.0, 1.2, 2.5, 3.0, 1.0, 0.8, 0.9, 2.0,
    2.5, 2.5, 1.5, 1.5, 1.5,
];

#[derive(Clone, Debug)]
pub struct Order {
    pub customer: usize,
    pub items: Vec<usize>,
}

/// Orders over time; each customer has two favourite bundles.
pub fn generate(customers: usize, orders_each: usize, seed: u64) -> Vec<Order> {
    let mut rng = Rng::new(seed);
    let total: f64 = POPULAR.iter().sum();
    let popular = |rng: &mut Rng| {
        let mut x = rng.f64() * total;
        for (i, w) in POPULAR.iter().enumerate() {
            if x < *w {
                return i;
            }
            x -= w;
        }
        POPULAR.len() - 1
    };
    let mut out = Vec::new();
    for c in 0..customers {
        let likes = [
            rng.range(0, BUNDLES.len() as i64) as usize,
            rng.range(0, BUNDLES.len() as i64) as usize,
        ];
        for _ in 0..orders_each {
            let mut basket: HashSet<usize> = HashSet::new();
            let bundle = BUNDLES[likes[rng.range(0, 2) as usize]];
            for &p in bundle {
                if rng.chance(0.55) {
                    basket.insert(p);
                }
            }
            for _ in 0..rng.range(1, 4) {
                basket.insert(popular(&mut rng));
            }
            let mut items: Vec<usize> = basket.into_iter().collect();
            items.sort();
            out.push(Order { customer: c, items });
        }
    }
    out
}

pub const MIN_LIFT: f64 = 1.1;

#[derive(Debug, Clone)]
pub struct Pair {
    pub other: usize,
    pub together: usize,
    pub lift: f64,
    /// P(other | this)
    pub confidence: f64,
}

pub struct Baskets {
    n: f64,
    count: Vec<usize>,
    pair: HashMap<(usize, usize), usize>,
}

impl Baskets {
    pub fn new(orders: &[Order]) -> Self {
        let mut count = vec![0; PRODUCTS.len()];
        let mut pair = HashMap::new();
        for o in orders {
            for (k, &a) in o.items.iter().enumerate() {
                count[a] += 1;
                for &b in &o.items[k + 1..] {
                    *pair.entry((a.min(b), a.max(b))).or_insert(0) += 1;
                }
            }
        }
        Baskets {
            n: orders.len() as f64,
            count,
            pair,
        }
    }

    /// Products most often bought with `item`, by lift, seen together at least `min_together` times
    /// and more often than chance.
    pub fn together(&self, item: usize, min_together: usize, k: usize) -> Vec<Pair> {
        let mut out: Vec<Pair> = (0..PRODUCTS.len())
            .filter(|&b| b != item)
            .filter_map(|b| {
                let together = *self.pair.get(&(item.min(b), item.max(b)))?;
                (together >= min_together).then(|| {
                    let (pa, pb) = (
                        self.count[item] as f64 / self.n,
                        self.count[b] as f64 / self.n,
                    );
                    Pair {
                        other: b,
                        together,
                        lift: (together as f64 / self.n) / (pa * pb),
                        confidence: together as f64 / self.count[item] as f64,
                    }
                })
            })
            .collect();
        // Lift at or below 1 means "no more often than chance": not worth showing.
        out.retain(|p| p.lift > MIN_LIFT);
        out.sort_by(|a, b| b.lift.total_cmp(&a.lift));
        out.truncate(k);
        out
    }

    pub fn best_sellers(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..PRODUCTS.len()).collect();
        order.sort_by(|&a, &b| self.count[b].cmp(&self.count[a]));
        order
    }
}

/// Item-to-item cosine similarity over which customers bought each product.
pub struct Similar {
    sim: Vec<Vec<f64>>,
}

impl Similar {
    pub fn new(orders: &[Order]) -> Self {
        let mut buyers: Vec<HashSet<usize>> = vec![HashSet::new(); PRODUCTS.len()];
        for o in orders {
            for &i in &o.items {
                buyers[i].insert(o.customer);
            }
        }
        let sim = (0..PRODUCTS.len())
            .map(|a| {
                (0..PRODUCTS.len())
                    .map(|b| {
                        if a == b || buyers[a].is_empty() || buyers[b].is_empty() {
                            return 0.0;
                        }
                        buyers[a].intersection(&buyers[b]).count() as f64
                            / ((buyers[a].len() * buyers[b].len()) as f64).sqrt()
                    })
                    .collect()
            })
            .collect();
        Similar { sim }
    }

    /// Products the customer has not bought, most similar to what they have.
    pub fn recommend(&self, owned: &HashSet<usize>, k: usize) -> Vec<usize> {
        let mut scored: Vec<(usize, f64)> = (0..PRODUCTS.len())
            .filter(|p| !owned.contains(p))
            .map(|p| (p, owned.iter().map(|&o| self.sim[o][p]).sum()))
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        scored.into_iter().take(k).map(|(p, _)| p).collect()
    }
}

/// Hit rate at `k`: for each customer, the products of their last order they had never bought before
/// are hidden; does the top-k list built from earlier orders contain at least one of them?
pub fn hit_rate(orders: &[Order], k: usize, use_similarity: bool) -> (f64, usize) {
    let mut by_customer: HashMap<usize, Vec<&Order>> = HashMap::new();
    for o in orders {
        by_customer.entry(o.customer).or_default().push(o);
    }
    let history: Vec<Order> = by_customer
        .values()
        .flat_map(|os| os[..os.len() - 1].iter().map(|o| (*o).clone()))
        .collect();
    let baskets = Baskets::new(&history);
    let similar = Similar::new(&history);
    let best = baskets.best_sellers();
    let (mut hits, mut cases) = (0, 0);
    let mut customers: Vec<&usize> = by_customer.keys().collect();
    customers.sort();
    for c in customers {
        let os = &by_customer[c];
        let owned: HashSet<usize> = os[..os.len() - 1]
            .iter()
            .flat_map(|o| o.items.iter().copied())
            .collect();
        let new_items: Vec<usize> = os[os.len() - 1]
            .items
            .iter()
            .copied()
            .filter(|i| !owned.contains(i))
            .collect();
        if new_items.is_empty() {
            continue;
        }
        cases += 1;
        let list: Vec<usize> = if use_similarity {
            similar.recommend(&owned, k)
        } else {
            best.iter()
                .copied()
                .filter(|p| !owned.contains(p))
                .take(k)
                .collect()
        };
        hits += usize::from(list.iter().any(|p| new_items.contains(p)));
    }
    (hits as f64 / cases.max(1) as f64, cases)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coffee_goes_with_condensed_milk_not_with_nappies() {
        let orders = generate(800, 6, 1);
        let b = Baskets::new(&orders);
        let pairs = b.together(0, 10, 3);
        let names: Vec<usize> = pairs.iter().map(|p| p.other).collect();
        assert!(names.contains(&1) && names.contains(&2), "{names:?}");
        assert!(!names.contains(&15));
        assert!(pairs.iter().all(|p| p.lift > 1.0));
    }

    #[test]
    fn rare_coincidences_are_not_shown() {
        let orders = vec![
            Order {
                customer: 0,
                items: vec![9, 16],
            },
            Order {
                customer: 1,
                items: vec![3, 4],
            },
        ];
        assert!(Baskets::new(&orders).together(9, 10, 5).is_empty());
    }

    #[test]
    fn similarity_beats_best_sellers_on_held_out_orders() {
        let orders = generate(600, 6, 2);
        let (sim, _) = hit_rate(&orders, 5, true);
        let (pop, _) = hit_rate(&orders, 5, false);
        assert!(sim > pop, "similar {sim:.3} vs best-sellers {pop:.3}");
    }
}
