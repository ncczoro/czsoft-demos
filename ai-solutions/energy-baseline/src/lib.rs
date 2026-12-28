//! Says how much energy a measure in a building has really saved, whatever the weather did.
//!
//! Comparing two bills compares two winters. This program learns from the year before how the building
//! answers to the temperature, works out what it would have used in the new weather, and gives the
//! saving with a margin. It also rings when a day uses more than the building should.

use czai::ml::{Ols, Rng};
use czai::stats::{median, normal_quantile};

#[derive(Clone, Copy, Debug)]
pub struct Day {
    /// Average outside, °C.
    pub outside: f64,
    pub kwh: f64,
    pub open: bool,
}

/// How a building uses energy: a base, plus so much for each degree below or above the balance points.
#[derive(Clone, Debug)]
pub struct Building {
    pub heat_below: Option<f64>,
    pub cool_above: Option<f64>,
    fit: Ols,
    days: usize,
    /// How much one day's error says about the next.
    echo: f64,
    spread: f64,
}

fn row(d: &Day, heat: Option<f64>, cool: Option<f64>) -> Vec<f64> {
    let mut x = vec![1.0, f64::from(u8::from(d.open))];
    x.extend(heat.map(|b| (b - d.outside).max(0.0)));
    x.extend(cool.map(|b| (d.outside - b).max(0.0)));
    x
}

impl Building {
    /// Tries every pair of balance points and keeps the simplest that fits about as well as the best.
    pub fn learn(days: &[Day]) -> Option<Building> {
        let y: Vec<f64> = days.iter().map(|d| d.kwh).collect();
        let mut best: Option<(f64, Building)> = None;
        let heats = std::iter::once(None).chain((8..=20).map(|b| Some(f64::from(b))));
        for heat in heats {
            for cool in std::iter::once(None).chain((14..=26).map(|b| Some(f64::from(b)))) {
                if let (Some(h), Some(c)) = (heat, cool)
                    && c < h
                {
                    continue;
                }
                let x: Vec<Vec<f64>> = days.iter().map(|d| row(d, heat, cool)).collect();
                let Some(fit) = Ols::fit(&x, &y) else {
                    continue;
                };
                // A building does not use less when it gets colder: such a fit is chance.
                if fit.coefficients[2..].iter().any(|c| *c <= 0.0) {
                    continue;
                }
                let errors: Vec<f64> = x.iter().zip(&y).map(|(x, y)| y - fit.predict(x)).collect();
                let n = errors.len() as f64;
                let square: f64 = errors.iter().map(|e| e * e).sum::<f64>() / n;
                // Each further term has to earn its place (Bayesian information criterion).
                let terms = 2 + 2 * (usize::from(heat.is_some()) + usize::from(cool.is_some()));
                let score = n * square.ln() + terms as f64 * n.ln();
                if best.as_ref().is_none_or(|(s, _)| score < *s) {
                    let echo = errors.windows(2).map(|w| w[0] * w[1]).sum::<f64>()
                        / errors.iter().map(|e| e * e).sum::<f64>().max(1e-9);
                    let sizes: Vec<f64> = errors.iter().map(|e| e.abs()).collect();
                    let spread = median(&sizes) * 1.4826;
                    best = Some((
                        score,
                        Building {
                            heat_below: heat,
                            cool_above: cool,
                            fit,
                            days: days.len(),
                            echo: echo.clamp(0.0, 0.95),
                            spread,
                        },
                    ));
                }
            }
        }
        best.map(|(_, b)| b)
    }

    pub fn expected(&self, d: &Day) -> f64 {
        self.fit
            .predict(&row(d, self.heat_below, self.cool_above))
            .max(0.0)
    }

    /// Of the variation from day to day, how much the weather explains.
    pub fn explained(&self) -> f64 {
        self.fit.r2
    }

    /// kWh saved over `after`, and the margin that holds nine times out of ten.
    pub fn saved(&self, after: &[Day]) -> (f64, f64) {
        let should: f64 = after.iter().map(|d| self.expected(d)).sum();
        let used: f64 = after.iter().map(|d| d.kwh).sum();
        // Neighbouring days err in the same direction, so there are fewer independent days than days.
        let shrink = (1.0 - self.echo) / (1.0 + self.echo);
        let (n, m) = (self.days as f64 * shrink, after.len() as f64);
        let k = self.fit.coefficients.len() as f64;
        let error = self.fit.residual * m * (1.0 / (m * shrink) + 1.26 * k / 2.0 / n).sqrt();
        (should - used, normal_quantile(0.95) * error)
    }

    /// Days that used far more than they should: a valve left open, heating against cooling.
    pub fn waste<'a>(&self, days: &'a [Day]) -> Vec<(usize, &'a Day, f64)> {
        days.iter()
            .enumerate()
            .map(|(i, d)| (i, d, d.kwh - self.expected(d)))
            .filter(|(_, _, more)| *more > 4.0 * self.spread)
            .collect()
    }
}

/// An invented year. `cold`: how much colder than usual; `saving`: share of heating saved.
pub struct Weather {
    pub cold: f64,
    pub saving: f64,
}

pub fn year(rng: &mut Rng, w: &Weather, heat: f64, cool: f64) -> Vec<Day> {
    let (mut drift, mut habit) = (0.0, 0.0);
    (0..365)
        .map(|i| {
            // Cold spells last for days, and so do people's habits.
            drift = 0.8 * drift + rng.normal(0.0, 2.2);
            habit = 0.6 * habit + rng.normal(0.0, 14.0);
            let outside = 11.0 - 10.0 * (std::f64::consts::TAU * (i as f64 - 15.0) / 365.0).cos()
                + drift
                - w.cold;
            let open = i % 7 < 5;
            let kwh = 160.0
                + if open { 90.0 } else { 0.0 }
                + heat * (1.0 - w.saving) * (15.5 - outside).max(0.0)
                + cool * (outside - 21.0).max(0.0)
                + habit;
            Day {
                outside,
                kwh: kwh.max(20.0),
                open,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_finds_the_balance_points() {
        let mut rng = Rng::new(1);
        let b = Building::learn(&year(
            &mut rng,
            &Weather {
                cold: 0.0,
                saving: 0.0,
            },
            22.0,
            18.0,
        ))
        .unwrap();
        assert!(
            (14.0..=17.0).contains(&b.heat_below.unwrap()),
            "{:?}",
            b.heat_below
        );
        assert!(
            (19.0..=23.0).contains(&b.cool_above.unwrap()),
            "{:?}",
            b.cool_above
        );
        assert!(b.explained() > 0.9);
    }

    #[test]
    fn a_colder_year_is_not_a_loss() {
        let mut rng = Rng::new(2);
        let before = year(
            &mut rng,
            &Weather {
                cold: 0.0,
                saving: 0.0,
            },
            22.0,
            18.0,
        );
        let after = year(
            &mut rng,
            &Weather {
                cold: 3.0,
                saving: 0.15,
            },
            22.0,
            18.0,
        );
        let sum = |d: &[Day]| d.iter().map(|d| d.kwh).sum::<f64>();
        // The bill rose although the measure works.
        assert!(sum(&after) > sum(&before));
        let (saved, margin) = Building::learn(&before).unwrap().saved(&after);
        assert!(saved - margin > 0.0, "{saved} ± {margin}");
    }

    #[test]
    fn a_building_that_ignores_the_weather_gets_no_balance_point() {
        let mut rng = Rng::new(3);
        let b = Building::learn(&year(
            &mut rng,
            &Weather {
                cold: 0.0,
                saving: 0.0,
            },
            0.0,
            0.0,
        ))
        .unwrap();
        assert_eq!((b.heat_below, b.cool_above), (None, None));
    }

    #[test]
    fn a_night_with_open_windows_is_found() {
        let mut rng = Rng::new(4);
        let days = year(
            &mut rng,
            &Weather {
                cold: 0.0,
                saving: 0.0,
            },
            22.0,
            18.0,
        );
        let b = Building::learn(&days).unwrap();
        let mut next = year(
            &mut rng,
            &Weather {
                cold: 0.0,
                saving: 0.0,
            },
            22.0,
            18.0,
        );
        next[40].kwh += 140.0;
        let w = b.waste(&next);
        assert!(
            w.iter().any(|(i, ..)| *i == 40) && w.len() <= 3,
            "{}",
            w.len()
        );
    }
}
