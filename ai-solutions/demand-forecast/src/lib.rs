//! Daily sales forecasts that know the week and the lunar new year.
//!
//! Tết moves between late January and mid February, so "same day last year" puts the pre-Tết rush in
//! the wrong weeks. This demo forecasts from a level, a trend and weekday factors, then reshapes the
//! days around Tết with the effect learnt from earlier years, aligned on each year's Tết date. Each
//! method is compared on a window the forecast has not seen.

use czai::date::Date;
use czai::ml::Rng;
use czai::stats::{linear_fit, mean};

/// First day of Tết (mùng 1) by year.
pub const TET: &[(i32, (u32, u32))] = &[
    (2023, (1, 22)),
    (2024, (2, 10)),
    (2025, (1, 29)),
    (2026, (2, 17)),
    (2027, (2, 6)),
];

pub fn tet(year: i32) -> Option<Date> {
    TET.iter()
        .find(|(y, _)| *y == year)
        .and_then(|(y, (m, d))| Date::new(*y, *m, *d))
}

/// Days from the nearest Tết (negative before), if within the window that Tết affects.
pub fn days_from_tet(d: Date) -> Option<i64> {
    [d.year - 1, d.year, d.year + 1]
        .iter()
        .filter_map(|&y| tet(y))
        .map(|t| t.until(d))
        .find(|&k| (TET_BEFORE..=TET_AFTER).contains(&k))
}

pub const TET_BEFORE: i64 = -25;
pub const TET_AFTER: i64 = 12;

const WEEKDAY: [f64; 7] = [0.9, 0.92, 0.95, 0.98, 1.08, 1.22, 1.0];

/// The hidden Tết shape of the generated shop: a rush before, near-closure on the first days, recovery.
fn tet_shape(k: i64) -> f64 {
    match k {
        -25..=-15 => 1.0 + 0.04 * (k + 26) as f64,
        -14..=-4 => 1.5 + 0.06 * (k + 15) as f64,
        -3..=-1 => 2.3,
        0..=3 => 0.12,
        4..=7 => 0.55,
        8..=12 => 0.85,
        _ => 1.0,
    }
}

#[derive(Clone, Debug)]
pub struct Day {
    pub date: Date,
    pub units: f64,
}

/// Daily units for a shop from 2023-01-01 to `until`, with trend, weekdays, Tết, promotions and noise.
pub fn generate(until: Date, seed: u64) -> Vec<Day> {
    let mut rng = Rng::new(seed);
    let start = Date::new(2023, 1, 1).expect("date");
    let mut promo_left = 0;
    (0..=start.until(until))
        .map(|i| {
            let date = start.add_days(i);
            let trend = 800.0 * (1.0 + 0.08 * i as f64 / 365.0);
            let tet = days_from_tet(date).map_or(1.0, tet_shape);
            if promo_left == 0 && rng.chance(0.01) {
                promo_left = 3;
            }
            let promo = if promo_left > 0 {
                promo_left -= 1;
                1.3
            } else {
                1.0
            };
            let units =
                (trend * WEEKDAY[date.weekday() as usize] * tet * promo * rng.normal(1.0, 0.07))
                    .max(0.0)
                    .round();
            Day { date, units }
        })
        .collect()
}

/// Same weekday of the last observed week, repeated.
pub fn last_week(history: &[Day], dates: &[Date]) -> Vec<f64> {
    let last = &history[history.len() - 7..];
    dates
        .iter()
        .map(|d| {
            last.iter()
                .find(|h| h.date.weekday() == d.weekday())
                .map_or(0.0, |h| h.units)
        })
        .collect()
}

/// Same weekday 52 weeks earlier.
pub fn last_year(history: &[Day], dates: &[Date]) -> Vec<f64> {
    dates
        .iter()
        .map(|d| {
            history
                .iter()
                .find(|h| h.date == d.add_days(-364))
                .map_or(0.0, |h| h.units)
        })
        .collect()
}

/// Level, trend and weekday factors from days not affected by Tết.
pub struct Weekly {
    intercept: f64,
    slope: f64,
    origin: Date,
    factors: [f64; 7],
}

impl Weekly {
    pub fn fit(history: &[Day]) -> Self {
        let origin = history[0].date;
        let normal: Vec<&Day> = history
            .iter()
            .filter(|d| days_from_tet(d.date).is_none())
            .collect();
        let recent: Vec<&&Day> = normal.iter().rev().take(26 * 7).collect();
        let overall = mean(&recent.iter().map(|d| d.units).collect::<Vec<_>>());
        let mut factors = [1.0; 7];
        for (w, f) in factors.iter_mut().enumerate() {
            let same: Vec<f64> = recent
                .iter()
                .filter(|d| d.date.weekday() as usize == w)
                .map(|d| d.units)
                .collect();
            *f = mean(&same) / overall;
        }
        let last_year: Vec<&&Day> = normal.iter().rev().take(365).collect();
        let xs: Vec<f64> = last_year
            .iter()
            .map(|d| origin.until(d.date) as f64)
            .collect();
        let ys: Vec<f64> = last_year
            .iter()
            .map(|d| d.units / factors[d.date.weekday() as usize])
            .collect();
        let (intercept, slope) = linear_fit(&xs, &ys);
        Weekly {
            intercept,
            slope,
            origin,
            factors,
        }
    }

    pub fn predict(&self, d: Date) -> f64 {
        (self.intercept + self.slope * self.origin.until(d) as f64)
            * self.factors[d.weekday() as usize]
    }
}

/// Multiplier by day relative to Tết, learnt from earlier years as actual / weekly forecast.
pub fn learn_tet_effect(history: &[Day], weekly: &Weekly) -> Vec<f64> {
    (TET_BEFORE..=TET_AFTER)
        .map(|k| {
            let ratios: Vec<f64> = history
                .iter()
                .filter(|d| days_from_tet(d.date) == Some(k))
                .map(|d| d.units / weekly.predict(d.date).max(1.0))
                .collect();
            if ratios.is_empty() {
                1.0
            } else {
                mean(&ratios)
            }
        })
        .collect()
}

pub fn weekly_with_tet(history: &[Day], dates: &[Date]) -> Vec<f64> {
    let weekly = Weekly::fit(history);
    let effect = learn_tet_effect(history, &weekly);
    dates
        .iter()
        .map(|&d| {
            weekly.predict(d) * days_from_tet(d).map_or(1.0, |k| effect[(k - TET_BEFORE) as usize])
        })
        .collect()
}

pub fn weekly_only(history: &[Day], dates: &[Date]) -> Vec<f64> {
    let weekly = Weekly::fit(history);
    dates.iter().map(|&d| weekly.predict(d)).collect()
}

/// Mean absolute percentage error, over days with sales.
pub fn mape(actual: &[f64], forecast: &[f64]) -> f64 {
    let pairs: Vec<(f64, f64)> = actual
        .iter()
        .zip(forecast)
        .filter(|(a, _)| **a > 0.0)
        .map(|(a, f)| (*a, *f))
        .collect();
    pairs.iter().map(|(a, f)| (a - f).abs() / a).sum::<f64>() / pairs.len().max(1) as f64
}

/// History before `from` and the actual days `from..=to`.
pub fn split(data: &[Day], from: Date, to: Date) -> (Vec<Day>, Vec<Day>) {
    let history = data
        .iter()
        .filter(|d| d.date.days() < from.days())
        .cloned()
        .collect();
    let test = data
        .iter()
        .filter(|d| d.date.days() >= from.days() && d.date.days() <= to.days())
        .cloned()
        .collect();
    (history, test)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Date {
        Date::parse(s).unwrap()
    }

    #[test]
    fn days_are_counted_from_the_right_tet() {
        assert_eq!(days_from_tet(d("2026-02-17")), Some(0));
        assert_eq!(days_from_tet(d("2026-02-10")), Some(-7));
        assert_eq!(days_from_tet(d("2025-01-25")), Some(-4));
        assert_eq!(days_from_tet(d("2026-06-01")), None);
    }

    #[test]
    fn the_tet_calendar_beats_last_year_around_tet() {
        let data = generate(d("2026-03-31"), 1);
        let (history, test) = split(&data, d("2026-01-20"), d("2026-03-10"));
        let dates: Vec<Date> = test.iter().map(|t| t.date).collect();
        let actual: Vec<f64> = test.iter().map(|t| t.units).collect();
        let with_tet = mape(&actual, &weekly_with_tet(&history, &dates));
        let year = mape(&actual, &last_year(&history, &dates));
        let weekly = mape(&actual, &weekly_only(&history, &dates));
        assert!(with_tet < 0.15, "{with_tet}");
        assert!(
            with_tet < year / 2.0 && with_tet < weekly / 2.0,
            "tet {with_tet}, last year {year}, weekly {weekly}"
        );
    }

    #[test]
    fn away_from_tet_the_weekly_model_beats_last_week() {
        let data = generate(d("2026-08-31"), 2);
        let (history, test) = split(&data, d("2026-06-01"), d("2026-07-31"));
        let dates: Vec<Date> = test.iter().map(|t| t.date).collect();
        let actual: Vec<f64> = test.iter().map(|t| t.units).collect();
        assert!(
            mape(&actual, &weekly_only(&history, &dates))
                < mape(&actual, &last_week(&history, &dates))
        );
    }
}
