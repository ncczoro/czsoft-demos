//! Which advertising earns its money? Estimated from weekly spend and sales, without tracking anyone.
//!
//! Two things make the plain comparison wrong: advertising works on for weeks after it is paid for
//! (adstock), and every channel fills up, so that the tenth thousand brings less than the first
//! (saturation). The model learns both per channel, keeps effects from going negative, and says
//! how sure it is. Channels that always move together are reported as impossible to tell apart.

use czai::ml::Rng;
use czai::stats::{mean, quantile};

pub const CHANNELS: [&str; 4] = ["Search", "Social", "TV", "Outdoor"];
const N: usize = CHANNELS.len();
pub const WEEKS: usize = 156;

#[derive(Clone, Debug)]
pub struct Data {
    /// spend[week][channel]
    pub spend: Vec<[f64; N]>,
    pub promotion: Vec<bool>,
    pub sales: Vec<f64>,
}

/// How a channel works: the share of an effect left after a week, the spend at which half of the
/// possible effect is reached, and that possible effect in sales per week.
#[derive(Clone, Copy, Debug, Default)]
pub struct Curve {
    pub decay: f64,
    pub half: f64,
    pub top: f64,
}

pub fn adstock(spend: impl Iterator<Item = f64>, decay: f64) -> Vec<f64> {
    let mut carried = 0.0;
    spend
        .map(|s| {
            carried = s + decay * carried;
            carried
        })
        .collect()
}

impl Curve {
    pub fn effect(&self, spend: impl Iterator<Item = f64>) -> Vec<f64> {
        adstock(spend, self.decay)
            .into_iter()
            .map(|x| self.top * x / (x + self.half))
            .collect()
    }
}

/// Sales a channel brought in over the whole period.
pub fn contribution(c: &Curve, data: &Data, channel: usize) -> f64 {
    c.effect(data.spend.iter().map(|s| s[channel])).iter().sum()
}

/// A generated business with known curves. `together` makes TV and outdoor run at the same time.
pub fn generate(seed: u64, together: bool) -> (Data, [Curve; N]) {
    let mut rng = Rng::new(seed);
    let base_spend = [12.0, 9.0, 25.0, 6.0];
    let truth: [Curve; N] = std::array::from_fn(|c| Curve {
        decay: [0.1, 0.35, 0.65, 0.55][c] + rng.normal(0.0, 0.05),
        half: base_spend[c] * [0.8, 1.5, 2.5, 2.0][c] * (0.7 + 0.6 * rng.f64()),
        top: [70.0, 60.0, 110.0, 30.0][c] * (0.6 + 0.8 * rng.f64()),
    });
    let year = |w: usize| std::f64::consts::TAU * w as f64 / 52.0;
    let mut spend = Vec::new();
    let (mut tv_on, mut outdoor_on) = (false, false);
    for w in 0..WEEKS {
        if rng.chance(0.2) {
            tv_on = !tv_on;
        }
        if rng.chance(0.15) {
            outdoor_on = !outdoor_on;
        }
        let outdoor = if together { tv_on } else { outdoor_on };
        // Budgets rise before the busy season, which is what misleads a plain comparison.
        let busy = 1.0 + 0.35 * year(w).cos();
        let noise = |rng: &mut Rng, sd: f64| rng.normal(1.0, sd).clamp(0.2, 2.0);
        spend.push([
            base_spend[0] * busy * noise(&mut rng, 0.25),
            base_spend[1] * busy * noise(&mut rng, 0.35),
            if tv_on {
                base_spend[2] * 1.8 * noise(&mut rng, 0.15)
            } else {
                0.0
            },
            if outdoor {
                base_spend[3] * 1.8 * noise(&mut rng, 0.15)
            } else {
                0.0
            },
        ]);
    }
    let promotion: Vec<bool> = (0..WEEKS).map(|_| rng.chance(0.12)).collect();
    let mut data = Data {
        spend,
        promotion,
        sales: vec![],
    };
    let effects: Vec<Vec<f64>> = truth
        .iter()
        .enumerate()
        .map(|(c, t)| t.effect(data.spend.iter().map(|s| s[c])))
        .collect();
    data.sales = (0..WEEKS)
        .map(|w| {
            let own = 300.0
                + 0.3 * w as f64
                + 60.0 * year(w).cos()
                + if data.promotion[w] { 40.0 } else { 0.0 };
            own + effects.iter().map(|e| e[w]).sum::<f64>() + rng.normal(0.0, 14.0)
        })
        .collect();
    (data, truth)
}

const CONTROLS: usize = 7;

fn controls(data: &Data) -> Vec<Vec<f64>> {
    let year = |w: usize, k: f64| std::f64::consts::TAU * k * w as f64 / 52.0;
    let weeks = 0..data.spend.len();
    vec![
        weeks.clone().map(|_| 1.0).collect(),
        weeks.clone().map(|w| w as f64 / 100.0).collect(),
        weeks.clone().map(|w| year(w, 1.0).cos()).collect(),
        weeks.clone().map(|w| year(w, 1.0).sin()).collect(),
        weeks.clone().map(|w| year(w, 2.0).cos()).collect(),
        weeks.clone().map(|w| year(w, 2.0).sin()).collect(),
        weeks
            .map(|w| f64::from(u8::from(data.promotion[w])))
            .collect(),
    ]
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Least squares in which the advertising columns cannot have a negative effect. Returns the
/// coefficients and the squared error.
fn solve(gram: &[Vec<f64>], xy: &[f64], yy: f64) -> (Vec<f64>, f64) {
    let k = xy.len();
    let mut b = vec![0.0; k];
    for _ in 0..400 {
        let mut moved: f64 = 0.0;
        for j in 0..k {
            let rest: f64 = (0..k).filter(|i| *i != j).map(|i| gram[j][i] * b[i]).sum();
            let mut new = (xy[j] - rest) / gram[j][j].max(1e-9);
            if j >= CONTROLS {
                new = new.max(0.0);
            }
            moved = moved.max((new - b[j]).abs() * gram[j][j].sqrt());
            b[j] = new;
        }
        if moved < 0.01 {
            break;
        }
    }
    let explained: f64 = (0..k)
        .map(|i| b[i] * (2.0 * xy[i] - dot(&gram[i], &b)))
        .sum();
    (b, yy - explained)
}

/// Finds each channel's curve by trying decays and half points in turn until nothing improves.
pub fn fit(data: &Data, start: Option<[Curve; N]>, rounds: usize) -> [Curve; N] {
    let mut columns = controls(data);
    let usual: [f64; N] = std::array::from_fn(|c| {
        let paid: Vec<f64> = data
            .spend
            .iter()
            .map(|s| s[c])
            .filter(|s| *s > 0.0)
            .collect();
        mean(&paid).max(1e-6)
    });
    let mut curves = start.unwrap_or_else(|| {
        std::array::from_fn(|c| Curve {
            decay: 0.3,
            half: usual[c] * 1.5,
            top: 1.0,
        })
    });
    let shape = |c: usize, decay: f64, half: f64| {
        Curve {
            decay,
            half,
            top: 1.0,
        }
        .effect(data.spend.iter().map(|s| s[c]))
    };
    for (c, curve) in curves.iter().enumerate() {
        columns.push(shape(c, curve.decay, curve.half));
    }
    let k = columns.len();
    let mut gram: Vec<Vec<f64>> = (0..k)
        .map(|i| (0..k).map(|j| dot(&columns[i], &columns[j])).collect())
        .collect();
    let mut xy: Vec<f64> = columns.iter().map(|c| dot(c, &data.sales)).collect();
    let yy = dot(&data.sales, &data.sales);
    let (mut b, mut best) = solve(&gram, &xy, yy);
    for _ in 0..rounds {
        let before = best;
        for c in 0..N {
            let j = CONTROLS + c;
            for decay in [0.0, 0.15, 0.3, 0.45, 0.6, 0.7, 0.8] {
                for times in [0.5, 1.0, 2.0, 4.0] {
                    let half = usual[c] * times;
                    let column = shape(c, decay, half);
                    let kept = (gram.clone(), xy.clone());
                    for i in 0..k {
                        let d = if i == j {
                            dot(&column, &column)
                        } else {
                            dot(&column, &columns[i])
                        };
                        gram[i][j] = d;
                        gram[j][i] = d;
                    }
                    xy[j] = dot(&column, &data.sales);
                    let (new_b, error) = solve(&gram, &xy, yy);
                    if error < best {
                        (b, best) = (new_b, error);
                        columns[j] = column;
                        (curves[c].decay, curves[c].half) = (decay, half);
                    } else {
                        (gram, xy) = kept;
                    }
                }
            }
        }
        if before - best < before * 1e-6 {
            break;
        }
    }
    for (c, curve) in curves.iter_mut().enumerate() {
        curve.top = b[CONTROLS + c];
    }
    curves
}

/// The model's sales, week by week.
fn fitted(data: &Data, curves: &[Curve; N]) -> Vec<f64> {
    let effects: Vec<Vec<f64>> = curves
        .iter()
        .enumerate()
        .map(|(c, t)| t.effect(data.spend.iter().map(|s| s[c])))
        .collect();
    let rest: Vec<f64> = (0..data.sales.len())
        .map(|w| data.sales[w] - effects.iter().map(|e| e[w]).sum::<f64>())
        .collect();
    let columns = controls(data);
    let gram: Vec<Vec<f64>> = columns
        .iter()
        .map(|a| columns.iter().map(|b| dot(a, b)).collect())
        .collect();
    let xy: Vec<f64> = columns.iter().map(|c| dot(c, &rest)).collect();
    let (b, _) = solve(&gram, &xy, dot(&rest, &rest));
    (0..data.sales.len())
        .map(|w| {
            columns.iter().zip(&b).map(|(c, b)| c[w] * b).sum::<f64>()
                + effects.iter().map(|e| e[w]).sum::<f64>()
        })
        .collect()
}

/// Refits on sales rebuilt from shuffled blocks of errors, to see how far the answer could move.
pub fn uncertainty(
    data: &Data,
    curves: &[Curve; N],
    times: usize,
    rng: &mut Rng,
) -> Vec<[Curve; N]> {
    let base = fitted(data, curves);
    let errors: Vec<f64> = data.sales.iter().zip(&base).map(|(s, f)| s - f).collect();
    let n = errors.len();
    (0..times)
        .map(|_| {
            let mut again = data.clone();
            let mut w = 0;
            while w < n {
                let from = rng.range(0, (n - 6) as i64) as usize;
                for e in &errors[from..from + 6] {
                    if w < n {
                        again.sales[w] = base[w] + e;
                        w += 1;
                    }
                }
            }
            fit(&again, Some(*curves), 2)
        })
        .collect()
}

/// Pairs of channels whose spend moves together so closely that their effects cannot be separated.
pub fn inseparable(data: &Data) -> Vec<(usize, usize, f64)> {
    let mut out = Vec::new();
    for a in 0..N {
        for b in a + 1..N {
            let (x, y): (Vec<f64>, Vec<f64>) = data.spend.iter().map(|s| (s[a], s[b])).unzip();
            let (mx, my) = (mean(&x), mean(&y));
            let part = |v: &[f64], m: f64| v.iter().map(|x| (x - m).powi(2)).sum::<f64>().sqrt();
            let both: f64 = x.iter().zip(&y).map(|(x, y)| (x - mx) * (y - my)).sum();
            let r = both / (part(&x, mx) * part(&y, my)).max(1e-9);
            if r > 0.8 {
                out.push((a, b, r));
            }
        }
    }
    out
}

/// Sales per week when every week spends the same, once the carry-over has built up.
pub fn steady(curve: &Curve, spend: f64) -> f64 {
    let x = spend / (1.0 - curve.decay);
    curve.top * x / (x + curve.half)
}

/// Moves the same budget to where the next unit of money brings most, at most 30% per channel.
pub fn reallocate(curves: &[Curve; N], now: [f64; N]) -> [f64; N] {
    let mut plan = now;
    let step = now.iter().sum::<f64>() / 400.0;
    loop {
        let gain =
            |c: usize, by: f64| steady(&curves[c], plan[c] + by) - steady(&curves[c], plan[c]);
        let to = (0..N)
            .filter(|c| plan[*c] + step <= now[*c] * 1.3)
            .max_by(|a, b| gain(*a, step).total_cmp(&gain(*b, step)));
        let from = (0..N)
            .filter(|c| plan[*c] - step >= now[*c] * 0.7)
            .max_by(|a, b| gain(*a, -step).total_cmp(&gain(*b, -step)));
        match (to, from) {
            (Some(t), Some(f)) if t != f && gain(t, step) + gain(f, -step) > 1e-9 => {
                plan[t] += step;
                plan[f] -= step;
            }
            _ => return plan,
        }
    }
}

/// The plain comparison: sales explained by the same week's spend and nothing else.
pub fn plain(data: &Data) -> Option<[f64; N]> {
    let rows: Vec<Vec<f64>> = data
        .spend
        .iter()
        .map(|s| std::iter::once(1.0).chain(s.iter().copied()).collect())
        .collect();
    let fit = czai::ml::Ols::fit(&rows, &data.sales)?;
    Some(std::array::from_fn(|c| {
        fit.coefficients[c + 1] * data.spend.iter().map(|s| s[c]).sum::<f64>()
    }))
}

/// The middle 80% of a set of values.
pub fn interval(values: &[f64]) -> (f64, f64) {
    (quantile(values, 0.1), quantile(values, 0.9))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_carry_over_and_fill_up() {
        assert_eq!(adstock([10.0, 0.0, 0.0].into_iter(), 0.5), [10.0, 5.0, 2.5]);
        let c = Curve {
            decay: 0.0,
            half: 10.0,
            top: 100.0,
        };
        assert_eq!(c.effect([10.0].into_iter()), [50.0]);
        assert!(steady(&c, 20.0) - steady(&c, 10.0) < steady(&c, 10.0));
    }

    #[test]
    fn closer_to_the_truth_than_the_plain_comparison() {
        let (mut model, mut simple) = (0.0, 0.0);
        for seed in 0..6 {
            let (data, truth) = generate(seed, false);
            let curves = fit(&data, None, 6);
            let easy = plain(&data).unwrap();
            for c in 0..N {
                let real = contribution(&truth[c], &data, c);
                model += (contribution(&curves[c], &data, c) - real).abs();
                simple += (easy[c] - real).abs();
            }
        }
        assert!(model < simple * 0.7, "{model} against {simple}");
    }

    #[test]
    fn no_channel_is_said_to_reduce_sales() {
        let (mut data, _) = generate(1, false);
        // Sales that fall whenever search spend rises.
        for (s, spend) in data.sales.iter_mut().zip(&data.spend) {
            *s = 500.0 - 5.0 * spend[0];
        }
        assert!(fit(&data, None, 3).iter().all(|c| c.top >= 0.0));
    }

    #[test]
    fn channels_that_run_together_are_reported() {
        assert!(inseparable(&generate(1, false).0).is_empty());
        let pairs = inseparable(&generate(1, true).0);
        assert_eq!((pairs[0].0, pairs[0].1), (2, 3));
    }

    #[test]
    fn a_new_plan_keeps_the_budget_and_the_limits() {
        let (data, truth) = generate(2, false);
        let now: [f64; N] =
            std::array::from_fn(|c| mean(&data.spend.iter().map(|s| s[c]).collect::<Vec<_>>()));
        let plan = reallocate(&truth, now);
        assert!((plan.iter().sum::<f64>() - now.iter().sum::<f64>()).abs() < 1e-6);
        assert!(
            plan.iter()
                .zip(&now)
                .all(|(p, n)| *p >= n * 0.699 && *p <= n * 1.301)
        );
        let total = |s: &[f64; N]| (0..N).map(|c| steady(&truth[c], s[c])).sum::<f64>();
        assert!(total(&plan) >= total(&now));
    }
}
