//! Descriptive statistics used by the anomaly and forecasting demos.

pub fn mean(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        0.0
    } else {
        xs.iter().sum::<f64>() / xs.len() as f64
    }
}

/// Sample standard deviation.
pub fn std_dev(xs: &[f64]) -> f64 {
    if xs.len() < 2 {
        return 0.0;
    }
    let m = mean(xs);
    (xs.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (xs.len() - 1) as f64).sqrt()
}

/// Linear-interpolated quantile, q in [0, 1].
pub fn quantile(xs: &[f64], q: f64) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    let mut v = xs.to_vec();
    v.sort_by(f64::total_cmp);
    let pos = q.clamp(0.0, 1.0) * (v.len() - 1) as f64;
    let (lo, hi) = (pos.floor() as usize, pos.ceil() as usize);
    v[lo] + (v[hi] - v[lo]) * (pos - lo as f64)
}

pub fn median(xs: &[f64]) -> f64 {
    quantile(xs, 0.5)
}

/// Median absolute deviation, scaled to match the standard deviation for normal data.
pub fn mad(xs: &[f64]) -> f64 {
    let m = median(xs);
    let deviations: Vec<f64> = xs.iter().map(|x| (x - m).abs()).collect();
    1.4826 * median(&deviations)
}

/// How unusual `x` is against `xs`, robust to the outliers it is looking for.
pub fn robust_z(x: f64, xs: &[f64]) -> f64 {
    let spread = mad(xs);
    if spread == 0.0 {
        0.0
    } else {
        (x - median(xs)) / spread
    }
}

/// Exponentially weighted moving average.
pub fn ewma(xs: &[f64], alpha: f64) -> Vec<f64> {
    let mut out = Vec::with_capacity(xs.len());
    let mut level = match xs.first() {
        Some(&x) => x,
        None => return out,
    };
    for &x in xs {
        level = alpha * x + (1.0 - alpha) * level;
        out.push(level);
    }
    out
}

/// Least-squares line y = a + b·x. Returns (a, b).
pub fn linear_fit(xs: &[f64], ys: &[f64]) -> (f64, f64) {
    let (mx, my) = (mean(xs), mean(ys));
    let sxx: f64 = xs.iter().map(|x| (x - mx).powi(2)).sum();
    let sxy: f64 = xs.iter().zip(ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let b = if sxx == 0.0 { 0.0 } else { sxy / sxx };
    (my - b * mx, b)
}

/// The share of a standard normal distribution below `z` (error under 1e-7).
pub fn normal_cdf(z: f64) -> f64 {
    let x = z.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.5 * x);
    let poly = [
        -1.265_512_23,
        1.000_023_68,
        0.374_091_96,
        0.096_784_18,
        -0.186_288_06,
        0.278_868_07,
        -1.135_203_98,
        1.488_515_87,
        -0.822_152_23,
        0.170_872_77,
    ];
    let series = poly.iter().rev().fold(0.0, |acc, c| acc * t + c);
    let tail = t * (series - x * x).exp() / 2.0;
    if z >= 0.0 { 1.0 - tail } else { tail }
}

/// The value that a share `p` of a standard normal distribution lies below.
pub fn normal_quantile(p: f64) -> f64 {
    let (mut low, mut high) = (-9.0, 9.0);
    for _ in 0..60 {
        let mid = f64::midpoint(low, high);
        if normal_cdf(mid) < p {
            low = mid;
        } else {
            high = mid;
        }
    }
    f64::midpoint(low, high)
}

/// The chance of a value at least this far from zero, in either direction.
pub fn two_sided_p(z: f64) -> f64 {
    2.0 * normal_cdf(-z.abs())
}

/// The chance that a chi-squared variable with `k` degrees of freedom is above `x`
/// (Wilson and Hilferty's approximation; exact for one degree).
pub fn chi_squared_p(x: f64, k: usize) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    if k == 1 {
        return two_sided_p(x.sqrt());
    }
    let k = k as f64;
    let spread = 2.0 / (9.0 * k);
    normal_cdf(-((x / k).cbrt() - (1.0 - spread)) / spread.sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basics() {
        let xs = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
        assert_eq!(mean(&xs), 5.0);
        assert!((std_dev(&xs) - 2.138).abs() < 0.001);
        assert_eq!(median(&xs), 4.5);
        assert_eq!(quantile(&[1.0, 2.0, 3.0, 4.0, 5.0], 0.25), 2.0);
    }

    #[test]
    fn robust_z_ignores_the_outlier_it_flags() {
        let xs = [10.0, 11.0, 9.0, 10.0, 12.0, 10.0, 95.0];
        assert!(robust_z(95.0, &xs) > 10.0);
        assert!(robust_z(11.0, &xs).abs() < 1.5);
    }

    #[test]
    fn fits_a_line() {
        let (a, b) = linear_fit(&[1.0, 2.0, 3.0], &[3.0, 5.0, 7.0]);
        assert!((a - 1.0).abs() < 1e-9 && (b - 2.0).abs() < 1e-9);
        assert_eq!(ewma(&[10.0, 20.0], 0.5), vec![10.0, 15.0]);
    }

    #[test]
    fn normal_and_chi_squared_match_the_tables() {
        for (z, p) in [
            (0.0, 0.5),
            (1.0, 0.841_345),
            (1.96, 0.975_002),
            (-2.575_829, 0.005),
        ] {
            assert!((normal_cdf(z) - p).abs() < 1e-5, "{z}");
        }
        assert!((normal_quantile(0.975) - 1.959_964).abs() < 1e-4);
        assert!((two_sided_p(1.644_854) - 0.1).abs() < 1e-5);
        assert!((chi_squared_p(3.841_459, 1) - 0.05).abs() < 1e-5);
        assert!((chi_squared_p(18.307, 10) - 0.05).abs() < 2e-3);
        assert_eq!(chi_squared_p(0.0, 3), 1.0);
    }
}
