//! Plans a battery for the next day: when to charge, when to give back, from hourly prices, sun and use.
//!
//! No model: tomorrow's prices are published, and the best plan can be calculated exactly. The program
//! steps back from midnight, and for each hour and each level of charge keeps the cheapest way on.
//! Losses, wear and grid fees count, so the battery stands still when moving energy costs more than it earns.

use czai::ml::Rng;

#[derive(Clone, Copy, Debug)]
pub struct Battery {
    pub capacity: f64,
    /// kWh that can go in or out within an hour.
    pub power: f64,
    /// Share that comes back of what goes in, for the whole round.
    pub round_trip: f64,
    /// What a kWh taken out costs in lifetime.
    pub wear: f64,
    /// It never goes below this share, to live longer and to have something left when the power fails.
    pub reserve: f64,
}

#[derive(Clone, Debug)]
pub struct Day {
    /// Market price per kWh, may be negative.
    pub price: Vec<f64>,
    pub sun: Vec<f64>,
    pub load: Vec<f64>,
    /// Added to every kWh bought; not paid back for a kWh sold.
    pub fee: f64,
}

/// What the house pays for one hour: `grid` is what it takes, negative when it gives.
fn pay(day: &Day, h: usize, grid: f64) -> f64 {
    if grid > 0.0 {
        grid * (day.price[h] + day.fee)
    } else {
        grid * day.price[h]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// Change of the charge in each hour, in kWh inside the battery.
    pub moves: Vec<f64>,
    pub cost: f64,
}

/// Steps per hour of full power. More steps cost more time and change little.
const STEPS: usize = 10;

impl Battery {
    /// What the meter sees when the charge changes by `by`: losses are half on the way in, half on the way out.
    fn at_meter(&self, by: f64) -> f64 {
        let half = self.round_trip.sqrt();
        if by > 0.0 { by / half } else { by * half }
    }

    fn cost(&self, day: &Day, h: usize, by: f64) -> f64 {
        let worn = if by < 0.0 { -by * self.wear } else { 0.0 };
        pay(day, h, day.load[h] - day.sun[h] + self.at_meter(by)) + worn
    }

    /// What the day costs with these moves.
    pub fn total(&self, day: &Day, moves: &[f64]) -> f64 {
        moves
            .iter()
            .enumerate()
            .map(|(h, by)| self.cost(day, h, *by))
            .sum()
    }

    /// The cheapest plan that ends the day with at least as much charge as it began.
    pub fn plan(&self, day: &Day, start: f64) -> Plan {
        // The largest move is limited at the meter, in both directions.
        let half = self.round_trip.sqrt();
        let step = self.power * half / STEPS as f64;
        let low = self.capacity * self.reserve;
        // The levels are counted from the start, so that the plan can end exactly there.
        let down = ((start - low) / step + 1e-9).floor().max(0.0) as usize;
        let up = ((self.capacity - start) / step + 1e-9).floor() as usize;
        let levels = down + up + 1;
        let hours = day.price.len();
        let mut next: Vec<f64> = (0..levels)
            .map(|l| if l >= down { 0.0 } else { f64::INFINITY })
            .collect();
        let mut choice = vec![vec![0i32; levels]; hours];
        let out = ((self.power / half) / step + 1e-9).floor() as i32;
        for h in (0..hours).rev() {
            // The cost of a move does not depend on the level.
            let moves: Vec<(i32, f64)> = (-out..=STEPS as i32)
                .map(|m| (m, self.cost(day, h, f64::from(m) * step)))
                .collect();
            let mut now = vec![f64::INFINITY; levels];
            for l in 0..levels {
                for (m, cost) in &moves {
                    let to = l as i32 + m;
                    if to < 0 || to >= levels as i32 {
                        continue;
                    }
                    let c = cost + next[to as usize];
                    // Of two equal plans the one with less movement.
                    if c < now[l] - 1e-12 || (c < now[l] + 1e-12 && m.abs() < choice[h][l].abs()) {
                        now[l] = c;
                        choice[h][l] = *m;
                    }
                }
            }
            next = now;
        }
        let mut at = down as i32;
        let moves: Vec<f64> = (0..hours)
            .map(|h| {
                let m = choice[h][at as usize];
                at += m;
                f64::from(m) * step
            })
            .collect();
        Plan {
            cost: self.total(day, &moves),
            moves,
        }
    }

    /// What most batteries do: store what the sun gives too much, use it when the house needs it.
    pub fn own_use(&self, day: &Day, start: f64) -> Plan {
        let half = self.round_trip.sqrt();
        let mut charge = start;
        let moves: Vec<f64> = (0..day.price.len())
            .map(|h| {
                let left = day.sun[h] - day.load[h];
                let by = if left > 0.0 {
                    (left.min(self.power) * half).min(self.capacity - charge)
                } else {
                    -((-left).min(self.power) / half)
                        .min(charge - self.capacity * self.reserve)
                        .max(0.0)
                };
                charge += by;
                by
            })
            .collect();
        Plan {
            cost: self.total(day, &moves),
            moves,
        }
    }

    /// The other usual setting: charge from one to five at night, give back from five to nine in the evening.
    pub fn timer(&self, day: &Day, start: f64) -> Plan {
        let half = self.round_trip.sqrt();
        let mut charge = start;
        let moves: Vec<f64> = (0..day.price.len())
            .map(|h| {
                let by = match h {
                    1..5 => (self.power * half).min(self.capacity - charge),
                    17..21 => {
                        let need = (day.load[h] - day.sun[h]).clamp(0.0, self.power);
                        -(need / half)
                            .min(charge - self.capacity * self.reserve)
                            .max(0.0)
                    }
                    _ => 0.0,
                };
                charge += by;
                by
            })
            .collect();
        Plan {
            cost: self.total(day, &moves),
            moves,
        }
    }
}

/// The charge after each hour.
pub fn levels(start: f64, moves: &[f64]) -> Vec<f64> {
    let mut at = start;
    moves
        .iter()
        .map(|m| {
            at += m;
            at
        })
        .collect()
}

/// An invented day of a small shop with panels on the roof. `season`: 0 deep winter, 1 high summer.
pub fn day(rng: &mut Rng, season: f64) -> Day {
    let clouds = 0.3 + 0.7 * rng.f64();
    let base = 0.09 + 0.05 * (1.0 - season) + rng.normal(0.0, 0.02);
    let evening = 0.05 + 0.10 * rng.f64();
    let sun: Vec<f64> = (0..24)
        .map(|h| {
            let height = ((h as f64 - 12.5) / (4.0 + 4.0 * season)).powi(2);
            (12.0
                * (0.25 + 0.75 * season)
                * clouds
                * (1.0 - height).max(0.0)
                * (0.85 + 0.3 * rng.f64()))
            .max(0.0)
        })
        .collect();
    let price = (0..24)
        .map(|h| {
            let h = h as f64;
            let peak = |at: f64, wide: f64| (-((h - at) / wide).powi(2)).exp();
            // Much sun everywhere pushes the price at noon down, on some days below zero.
            base + 0.6 * evening * peak(8.0, 1.8) + evening * peak(19.0, 2.2)
                - 0.13 * season * clouds * peak(13.0, 2.6)
                - 0.02 * peak(3.0, 2.5)
                + rng.normal(0.0, 0.006)
        })
        .collect();
    let load = (0..24)
        .map(|h| {
            if (8..20).contains(&h) {
                3.5 + 1.5 * rng.f64()
            } else {
                1.0 + 0.4 * rng.f64()
            }
        })
        .collect();
    Day {
        price,
        sun,
        load,
        fee: 0.11,
    }
}

/// What somebody expects the evening before: the same prices, but a guess at sun and use.
pub fn forecast(rng: &mut Rng, d: &Day) -> Day {
    let clouds = (1.0 + rng.normal(0.0, 0.25)).max(0.0);
    Day {
        price: d.price.clone(),
        sun: d
            .sun
            .iter()
            .map(|s| s * clouds * (1.0 + rng.normal(0.0, 0.15)).max(0.0))
            .collect(),
        load: d
            .load
            .iter()
            .map(|l| l * (1.0 + rng.normal(0.0, 0.2)).max(0.0))
            .collect(),
        fee: d.fee,
    }
}

pub const SHOP: Battery = Battery {
    capacity: 20.0,
    power: 5.0,
    round_trip: 0.9,
    wear: 0.02,
    reserve: 0.1,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(price: Vec<f64>) -> Day {
        let n = price.len();
        Day {
            price,
            sun: vec![0.0; n],
            load: vec![0.0; n],
            fee: 0.0,
        }
    }

    #[test]
    fn small_differences_are_not_worth_the_wear() {
        // Losses of ten percent and 2 cents of wear: buying at 0.20 pays from about 0.24 on.
        let near = SHOP.plan(&flat(vec![0.20, 0.23, 0.20, 0.23]), 2.0);
        assert!(near.moves.iter().all(|m| *m == 0.0) && near.cost == 0.0);
        assert!(SHOP.plan(&flat(vec![0.20, 0.30, 0.20, 0.30]), 2.0).cost < -0.3);
    }

    #[test]
    fn limits_hold_on_a_thousand_days() {
        let mut rng = Rng::new(1);
        for i in 0..1_000 {
            let d = day(&mut rng, i as f64 / 1_000.0);
            let start = SHOP.capacity * (0.1 + 0.9 * rng.f64());
            let p = SHOP.plan(&d, start);
            let l = levels(start, &p.moves);
            let low = SHOP.capacity * SHOP.reserve;
            assert!(
                l.iter()
                    .all(|x| *x >= low - 1e-6 && *x <= SHOP.capacity + 1e-6),
                "day {i}"
            );
            assert!(
                p.moves
                    .iter()
                    .all(|m| SHOP.at_meter(*m).abs() <= SHOP.power + 1e-6),
                "day {i}"
            );
            assert!(
                l[23] >= start - 1e-6,
                "day {i} ends with less than it began"
            );
        }
    }

    #[test]
    fn negative_prices_fill_the_battery() {
        let p = SHOP.plan(&flat(vec![0.1, -0.2, -0.2, 0.1]), 2.0);
        assert!(p.moves[1] > 4.0 && p.moves[2] > 4.0 && p.cost < 0.0);
    }

    #[test]
    fn no_other_plan_of_random_moves_is_cheaper() {
        let mut rng = Rng::new(2);
        let d = day(&mut rng, 0.6);
        let best = SHOP.plan(&d, 5.0);
        for _ in 0..20_000 {
            let mut at: f64 = 5.0;
            let mut moves: Vec<f64> = (0..23)
                .map(|_| {
                    let by = (rng.f64() * 9.0 - 4.5).clamp(2.0 - at, 20.0 - at);
                    at += by;
                    by
                })
                .collect();
            // Back to the start in the last hour, if that is possible.
            moves.push((5.0 - at).clamp(-4.5, 4.5));
            if at + moves[23] >= 5.0 - 1e-9 {
                assert!(SHOP.total(&d, &moves) >= best.cost - 0.02);
            }
        }
    }
}
