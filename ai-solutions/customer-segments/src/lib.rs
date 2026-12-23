//! Customer segments from recency, frequency and spend (RFM), named with an action.
//!
//! Three numbers per customer: days since the last order, orders in the last year, spend in the last
//! year. They are log-scaled and standardised, grouped with k-means (k chosen by silhouette), and each
//! group is named by where its centre sits compared with the typical customer.

use czai::ml::{Rng, Scaler, kmeans, silhouette};
use czai::stats::median;

#[derive(Clone, Debug)]
pub struct Customer {
    pub id: String,
    pub recency_days: f64,
    pub orders: f64,
    /// Thousand đồng in the last 12 months.
    pub spend: f64,
    /// The persona that generated it (known only for generated data).
    pub persona: usize,
}

pub const PERSONAS: &[&str] = &["champion", "loyal", "new", "at risk", "hibernating"];

/// Customers from five hidden personas.
pub fn generate(n: usize, seed: u64) -> Vec<Customer> {
    let mut rng = Rng::new(seed);
    let shares = [0.1, 0.2, 0.2, 0.15, 0.35];
    (0..n)
        .map(|i| {
            let mut pick = rng.f64();
            let mut persona = 0;
            while persona < shares.len() - 1 && pick > shares[persona] {
                pick -= shares[persona];
                persona += 1;
            }
            let (recency, orders, basket) = match persona {
                0 => (
                    rng.range(1, 20) as f64,
                    rng.range(12, 40) as f64,
                    rng.normal(900.0, 250.0),
                ),
                1 => (
                    rng.range(5, 45) as f64,
                    rng.range(5, 14) as f64,
                    rng.normal(450.0, 120.0),
                ),
                2 => (
                    rng.range(1, 30) as f64,
                    rng.range(1, 3) as f64,
                    rng.normal(400.0, 150.0),
                ),
                3 => (
                    rng.range(90, 200) as f64,
                    rng.range(4, 12) as f64,
                    rng.normal(550.0, 150.0),
                ),
                _ => (
                    rng.range(180, 365) as f64,
                    rng.range(1, 3) as f64,
                    rng.normal(250.0, 80.0),
                ),
            };
            Customer {
                id: format!("KH-{:05}", 30_000 + i),
                recency_days: recency,
                orders,
                spend: orders * basket.max(60.0),
                persona,
            }
        })
        .collect()
}

fn features(c: &Customer) -> Vec<f64> {
    vec![
        (1.0 + c.recency_days).ln(),
        (1.0 + c.orders).ln(),
        (1.0 + c.spend).ln(),
    ]
}

#[derive(Debug, Clone)]
pub struct Segment {
    pub name: &'static str,
    pub action: &'static str,
    pub members: Vec<usize>,
    pub median_recency: f64,
    pub median_orders: f64,
    pub median_spend: f64,
    pub revenue_share: f64,
}

const CHAMPIONS: (&str, &str) = (
    "Champions",
    "Early access, referral programme; do not discount",
);
const LOYAL: (&str, &str) = ("Loyal", "Cross-sell, loyalty points");

/// A name and an action from the centre's position: `r`, `f`, `m` are standard deviations from the
/// typical customer (negative recency = bought recently).
/// Recent, frequent segments are all "Loyal" here; [`segment`] renames the strongest one "Champions".
pub fn name_for(r: f64, f: f64, m: f64) -> (&'static str, &'static str) {
    match (r < 0.0, f > 0.0, m > 0.0) {
        (true, true, _) => LOYAL,
        (true, false, _) => ("New", "Welcome series, second-order offer within 30 days"),
        (false, true, _) => ("At risk", "Personal call or win-back offer now"),
        (false, false, true) => ("Lapsed big spenders", "Ask why they left; targeted offer"),
        (false, false, false) => ("Hibernating", "Low-cost reminder; stop paid ads to them"),
    }
}

pub struct Segmentation {
    pub k: usize,
    pub silhouettes: Vec<(usize, f64)>,
    pub segments: Vec<Segment>,
}

pub fn segment(customers: &[Customer], seed: u64) -> Segmentation {
    let rows: Vec<Vec<f64>> = customers.iter().map(features).collect();
    let scaler = Scaler::fit(&rows);
    let points: Vec<Vec<f64>> = rows.iter().map(|r| scaler.apply(r)).collect();
    let mut silhouettes = Vec::new();
    // (silhouette, k, assignment, centroids)
    type Fit = (f64, usize, Vec<usize>, Vec<Vec<f64>>);
    let mut best: Option<Fit> = None;
    // Silhouette is O(n²): estimate it on a sample.
    let sample: Vec<usize> = (0..points.len())
        .step_by((points.len() / 1500).max(1))
        .collect();
    let sample_points: Vec<Vec<f64>> = sample.iter().map(|&i| points[i].clone()).collect();
    for k in 3..=7 {
        // Best of three starts: k-means can settle in a poor split.
        let (assign, centroids) = (0..3)
            .map(|r| {
                let mut rng = Rng::new(seed + 101 * r + k as u64);
                let (assign, centroids) = kmeans(&points, k, 100, &mut rng);
                let inertia: f64 = points
                    .iter()
                    .zip(&assign)
                    .map(|(p, &c)| {
                        p.iter()
                            .zip(&centroids[c])
                            .map(|(a, b)| (a - b).powi(2))
                            .sum::<f64>()
                    })
                    .sum();
                (inertia, assign, centroids)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, a, c)| (a, c))
            .expect("runs");
        let s = silhouette(
            &sample_points,
            &sample.iter().map(|&i| assign[i]).collect::<Vec<_>>(),
            k,
        );
        silhouettes.push((k, s));
        if best.as_ref().is_none_or(|b| s > b.0) {
            best = Some((s, k, assign, centroids));
        }
    }
    let (_, k, assign, centroids) = best.expect("k");
    let total: f64 = customers.iter().map(|c| c.spend).sum();
    let mut segments: Vec<Segment> = (0..k)
        .map(|c| {
            let members: Vec<usize> = (0..customers.len()).filter(|&i| assign[i] == c).collect();
            let (name, action) = name_for(centroids[c][0], centroids[c][1], centroids[c][2]);
            let col = |f: fn(&Customer) -> f64| {
                median(
                    &members
                        .iter()
                        .map(|&i| f(&customers[i]))
                        .collect::<Vec<_>>(),
                )
            };
            Segment {
                name,
                action,
                median_recency: col(|c| c.recency_days),
                median_orders: col(|c| c.orders),
                median_spend: col(|c| c.spend),
                revenue_share: members.iter().map(|&i| customers[i].spend).sum::<f64>()
                    / total.max(1.0),
                members,
            }
        })
        .collect();
    segments.sort_by(|a, b| b.revenue_share.total_cmp(&a.revenue_share));
    // The loyal segment with the most orders is the champions.
    if let Some(top) = segments
        .iter_mut()
        .filter(|s| s.name == LOYAL.0)
        .max_by(|a, b| a.median_orders.total_cmp(&b.median_orders))
    {
        (top.name, top.action) = CHAMPIONS;
    }
    Segmentation {
        k,
        silhouettes,
        segments,
    }
}

/// Share of customers in a segment whose majority persona is their own.
pub fn purity(seg: &Segmentation, customers: &[Customer]) -> f64 {
    let right: usize = seg
        .segments
        .iter()
        .map(|s| {
            let mut counts = vec![0; PERSONAS.len()];
            for &m in &s.members {
                counts[customers[m].persona] += 1;
            }
            counts.into_iter().max().unwrap_or(0)
        })
        .sum();
    right as f64 / customers.len().max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_follow_the_centre() {
        assert_eq!(name_for(-1.0, 1.2, 1.1).0, "Loyal");
        assert_eq!(name_for(-0.8, -1.0, -0.5).0, "New");
        assert_eq!(name_for(1.0, 0.5, 0.4).0, "At risk");
        assert_eq!(name_for(1.2, -1.0, -1.0).0, "Hibernating");
    }

    #[test]
    fn recovers_the_hidden_personas() {
        let customers = generate(2000, 7);
        let seg = segment(&customers, 1);
        assert!((4..=6).contains(&seg.k), "k = {}", seg.k);
        assert!(
            purity(&seg, &customers) > 0.8,
            "purity {}",
            purity(&seg, &customers)
        );
        let names: Vec<&str> = seg.segments.iter().map(|s| s.name).collect();
        for wanted in ["Champions", "Loyal", "New", "At risk", "Hibernating"] {
            assert!(names.contains(&wanted), "{names:?}");
        }
    }

    #[test]
    fn every_customer_is_in_exactly_one_segment() {
        let customers = generate(500, 2);
        let seg = segment(&customers, 2);
        let mut seen = vec![0; customers.len()];
        for s in &seg.segments {
            for &m in &s.members {
                seen[m] += 1;
            }
        }
        assert!(seen.iter().all(|&n| n == 1));
    }
}
