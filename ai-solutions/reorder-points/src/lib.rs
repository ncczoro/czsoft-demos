//! When to reorder and how much, per product, from its own demand and its supplier's reliability.
//!
//! The usual rule ("reorder at 7 days of stock, order a month") treats a steady bestseller and an
//! erratic import the same. Here each product gets safety stock from the variability of its demand and
//! of its supplier's lead time, a reorder point, and an order size balancing ordering and holding costs
//! (EOQ). A year of simulated days compares both policies on stockouts and money tied up in stock.

use czai::ml::Rng;

#[derive(Clone, Debug)]
pub struct Product {
    pub sku: &'static str,
    pub name: &'static str,
    /// Units per day: mean and standard deviation.
    pub demand: (f64, f64),
    /// Supplier lead time in days: mean and standard deviation.
    pub lead_time: (f64, f64),
    /// Purchase cost per unit, đồng.
    pub cost: f64,
}

pub const PRODUCTS: &[Product] = &[
    Product {
        sku: "GAO5",
        name: "Gạo thơm 5kg",
        demand: (40.0, 6.0),
        lead_time: (3.0, 0.5),
        cost: 110_000.0,
    },
    Product {
        sku: "MI-TH",
        name: "Mì gói (thùng)",
        demand: (25.0, 5.0),
        lead_time: (2.0, 0.5),
        cost: 95_000.0,
    },
    Product {
        sku: "DAU1L",
        name: "Dầu ăn 1L",
        demand: (18.0, 4.0),
        lead_time: (4.0, 1.0),
        cost: 48_000.0,
    },
    Product {
        sku: "SUA-NK",
        name: "Sữa bột nhập khẩu",
        demand: (6.0, 3.0),
        lead_time: (21.0, 6.0),
        cost: 520_000.0,
    },
    Product {
        sku: "TA-L",
        name: "Tã em bé size L",
        demand: (9.0, 4.0),
        lead_time: (7.0, 2.0),
        cost: 260_000.0,
    },
    Product {
        sku: "BG3",
        name: "Bột giặt 3kg",
        demand: (12.0, 3.0),
        lead_time: (5.0, 1.0),
        cost: 135_000.0,
    },
    Product {
        sku: "NM500",
        name: "Nước mắm 500ml",
        demand: (15.0, 3.0),
        lead_time: (3.0, 0.5),
        cost: 38_000.0,
    },
    Product {
        sku: "CF-RX",
        name: "Cà phê rang xay 500g",
        demand: (5.0, 2.5),
        lead_time: (10.0, 4.0),
        cost: 145_000.0,
    },
];

/// Cost of placing one order (paperwork, delivery), đồng.
pub const ORDER_COST: f64 = 250_000.0;
/// Yearly cost of holding stock, as a share of its value (capital, space, spoilage).
pub const HOLDING_RATE: f64 = 0.25;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Policy {
    pub reorder_point: f64,
    pub order_quantity: f64,
}

/// "Reorder at 7 days of average demand, order 30 days."
pub fn rule_of_thumb(p: &Product) -> Policy {
    Policy {
        reorder_point: 7.0 * p.demand.0,
        order_quantity: 30.0 * p.demand.0,
    }
}

/// Standard normal distribution function (Abramowitz & Stegun 7.1.26, error below 1.5e-7).
pub fn normal_cdf(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.3275911 * x.abs() / std::f64::consts::SQRT_2);
    let poly = t
        * (0.254829592
            + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    let erf = 1.0 - poly * (-(x * x) / 2.0).exp();
    if x >= 0.0 {
        0.5 * (1.0 + erf)
    } else {
        0.5 * (1.0 - erf)
    }
}

/// z for a service level (share of order cycles without a stockout), by bisection.
pub fn z_for(service: f64) -> f64 {
    let (mut lo, mut hi) = (-8.0, 8.0);
    for _ in 0..80 {
        let mid = (lo + hi) / 2.0;
        if normal_cdf(mid) < service {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

/// Safety stock = z·√(L·σd² + d²·σL²); reorder point = d·L + safety stock; order quantity = EOQ.
pub fn statistical(p: &Product, service: f64) -> Policy {
    let (d, sd) = p.demand;
    let (l, sl) = p.lead_time;
    let safety = z_for(service) * (l * sd * sd + d * d * sl * sl).sqrt();
    let yearly = 365.0 * d;
    let eoq = (2.0 * yearly * ORDER_COST / (HOLDING_RATE * p.cost)).sqrt();
    Policy {
        reorder_point: d * l + safety,
        order_quantity: eoq.max(d),
    }
}

#[derive(Debug, Default, Clone)]
pub struct Year {
    pub demanded: f64,
    pub unmet: f64,
    pub stockout_days: usize,
    pub orders: usize,
    pub average_stock_value: f64,
}

impl Year {
    pub fn fill_rate(&self) -> f64 {
        1.0 - self.unmet / self.demanded.max(1.0)
    }
}

/// 365 days: demand each day, an order when stock plus incoming falls to the reorder point.
pub fn simulate(p: &Product, policy: Policy, seed: u64) -> Year {
    let mut rng = Rng::new(seed);
    let mut stock = policy.reorder_point + policy.order_quantity / 2.0;
    let mut incoming: Vec<(usize, f64)> = Vec::new();
    let mut y = Year::default();
    let mut stock_sum = 0.0;
    for day in 0..365 {
        incoming.retain(|&(arrives, qty)| {
            if arrives == day {
                stock += qty;
                false
            } else {
                true
            }
        });
        let demand = rng.normal(p.demand.0, p.demand.1).max(0.0).round();
        y.demanded += demand;
        if demand > stock {
            y.unmet += demand - stock;
            y.stockout_days += 1;
            stock = 0.0;
        } else {
            stock -= demand;
        }
        let on_order: f64 = incoming.iter().map(|i| i.1).sum();
        if stock + on_order <= policy.reorder_point {
            let lead = rng.normal(p.lead_time.0, p.lead_time.1).round().max(1.0) as usize;
            incoming.push((day + lead, policy.order_quantity.round()));
            y.orders += 1;
        }
        stock_sum += stock * p.cost;
    }
    y.average_stock_value = stock_sum / 365.0;
    y
}

/// The year averaged over several runs.
pub fn average_year(p: &Product, policy: Policy, runs: u64) -> Year {
    let years: Vec<Year> = (0..runs).map(|r| simulate(p, policy, 1000 + r)).collect();
    let n = runs as f64;
    Year {
        demanded: years.iter().map(|y| y.demanded).sum::<f64>() / n,
        unmet: years.iter().map(|y| y.unmet).sum::<f64>() / n,
        stockout_days: (years.iter().map(|y| y.stockout_days).sum::<usize>() as f64 / n).round()
            as usize,
        orders: (years.iter().map(|y| y.orders).sum::<usize>() as f64 / n).round() as usize,
        average_stock_value: years.iter().map(|y| y.average_stock_value).sum::<f64>() / n,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn z_matches_the_normal_table() {
        assert!((z_for(0.95) - 1.645).abs() < 0.01);
        assert!((z_for(0.99) - 2.326).abs() < 0.01);
        assert!(z_for(0.5).abs() < 1e-6);
    }

    #[test]
    fn unreliable_suppliers_get_more_safety_stock() {
        let steady = statistical(&PRODUCTS[0], 0.95);
        let import = statistical(&PRODUCTS[3], 0.95);
        let days = |p: Policy, prod: &Product| p.reorder_point / prod.demand.0;
        assert!(days(import, &PRODUCTS[3]) > 3.0 * days(steady, &PRODUCTS[0]));
    }

    #[test]
    fn the_statistical_policy_runs_out_far_less_on_erratic_products() {
        let p = &PRODUCTS[3];
        let thumb = average_year(p, rule_of_thumb(p), 20);
        let stat = average_year(p, statistical(p, 0.95), 20);
        assert!(stat.fill_rate() > 0.97, "{}", stat.fill_rate());
        assert!(
            thumb.fill_rate() < stat.fill_rate() - 0.05,
            "thumb {} vs stat {}",
            thumb.fill_rate(),
            stat.fill_rate()
        );
    }

    #[test]
    fn and_holds_less_stock_on_steady_ones() {
        let p = &PRODUCTS[0];
        let thumb = average_year(p, rule_of_thumb(p), 20);
        let stat = average_year(p, statistical(p, 0.95), 20);
        assert!(stat.average_stock_value < thumb.average_stock_value);
        assert!(stat.fill_rate() > 0.98);
    }
}
