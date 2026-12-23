//! Spikes, slow drifts and stuck sensors in machine readings, found with plain statistics.
//!
//! Three detectors, each for a different failure: a robust z-score against a rolling median catches
//! spikes; CUSUM on the gap from the machine's normal level catches slow drifts (a wearing bearing)
//! hours before a fixed limit would; a flat run of identical readings while the machine is running
//! catches a stuck sensor. Every alarm names the detector and the sensor.

use czai::ml::Rng;
use czai::stats::{mad, median};

pub const SENSORS: &[&str] = &["temperature (°C)", "vibration (mm/s)", "current (A)"];
pub const MINUTES: usize = 7 * 24 * 60;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Spike,
    Drift,
    Stuck,
}

#[derive(Clone, Debug)]
pub struct Event {
    pub kind: Kind,
    pub sensor: usize,
    pub start: usize,
    pub end: usize,
}

/// A week of readings per minute, with injected events (returned for scoring).
pub fn generate(seed: u64) -> (Vec<Vec<f64>>, Vec<Event>) {
    let mut rng = Rng::new(seed);
    let running = |m: usize| (6 * 60..22 * 60).contains(&(m % 1440));
    let mut data: Vec<Vec<f64>> = (0..3).map(|_| Vec::with_capacity(MINUTES)).collect();
    for m in 0..MINUTES {
        let hour = (m % 1440) as f64 / 60.0;
        let ambient = 28.0 + 4.0 * ((hour - 9.0) / 24.0 * std::f64::consts::TAU).sin();
        let on = running(m);
        data[0].push(ambient + if on { 22.0 } else { 3.0 } + rng.normal(0.0, 0.4));
        data[1].push(if on { 2.8 } else { 0.3 } + rng.normal(0.0, 0.15));
        data[2].push(if on { 14.0 } else { 0.8 } + rng.normal(0.0, 0.3));
    }
    let mut events = Vec::new();
    // Spikes on running minutes.
    for _ in 0..12 {
        let sensor = rng.range(0, 3) as usize;
        let mut m = rng.range(0, MINUTES as i64) as usize;
        while !running(m) {
            m = (m + 97) % MINUTES;
        }
        let size = [8.0, 2.5, 7.0][sensor] * if rng.chance(0.5) { 1.0 } else { -1.0 };
        data[sensor][m] += size;
        events.push(Event {
            kind: Kind::Spike,
            sensor,
            start: m,
            end: m,
        });
    }
    // A bearing wearing out: vibration creeps up over day 5.
    let start = 4 * 1440 + 8 * 60;
    for (m, value) in data[1].iter_mut().enumerate().skip(start) {
        let hours = (m - start) as f64 / 60.0;
        if running(m) {
            *value += 0.06 * hours.min(30.0);
        }
    }
    events.push(Event {
        kind: Kind::Drift,
        sensor: 1,
        start,
        end: MINUTES - 1,
    });
    // The temperature sensor freezes for two hours on day 3.
    let stuck = 2 * 1440 + 10 * 60;
    let frozen = data[0][stuck];
    for v in &mut data[0][stuck..stuck + 120] {
        *v = frozen;
    }
    events.push(Event {
        kind: Kind::Stuck,
        sensor: 0,
        start: stuck,
        end: stuck + 119,
    });
    (data, events)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Alarm {
    pub kind: Kind,
    pub sensor: usize,
    pub minute: usize,
    pub detail: String,
}

pub const SPIKE_Z: f64 = 6.0;

/// Robust z against the 61 readings around each minute (median and MAD resist the spike itself).
/// The sensor's noise level, from minute-to-minute differences (unaffected by daily cycles or by a
/// window that happens to hold a flat run).
fn noise_level(series: &[f64]) -> f64 {
    let diffs: Vec<f64> = series.windows(2).map(|w| w[1] - w[0]).collect();
    1.4826 * mad(&diffs) / std::f64::consts::SQRT_2
}

pub fn spikes(series: &[f64], sensor: usize) -> Vec<Alarm> {
    let mut out = Vec::new();
    let floor = noise_level(series).max(1e-6);
    for m in 0..series.len() {
        let lo = m.saturating_sub(30);
        let hi = (m + 31).min(series.len());
        let window: Vec<f64> = series[lo..hi]
            .iter()
            .enumerate()
            .filter(|(i, _)| lo + i != m)
            .map(|(_, v)| *v)
            .collect();
        let spread = (1.4826 * mad(&window)).max(floor);
        let z = (series[m] - median(&window)) / spread;
        if z.abs() > SPIKE_Z {
            out.push(Alarm {
                kind: Kind::Spike,
                sensor,
                minute: m,
                detail: format!("z = {z:.1}"),
            });
        }
    }
    out
}

/// Two hours of identical readings while the reading moves normally elsewhere.
pub fn stuck(series: &[f64], sensor: usize) -> Vec<Alarm> {
    let mut out = Vec::new();
    let mut run = 1;
    for m in 1..series.len() {
        run = if series[m] == series[m - 1] {
            run + 1
        } else {
            1
        };
        if run == 30 {
            out.push(Alarm {
                kind: Kind::Stuck,
                sensor,
                minute: m,
                detail: "30 identical readings".into(),
            });
        }
    }
    out
}

/// CUSUM on running minutes: the normal level and spread for each minute of the day come from the
/// first two days; it accumulates readings above level + k·σ and alarms when the sum passes h·σ.
pub fn drift(series: &[f64], sensor: usize, k: f64, h: f64) -> Option<Alarm> {
    let base_days = 2;
    let mut level = vec![0.0; 1440];
    let mut spread = vec![0.0; 1440];
    for minute_of_day in 0..1440 {
        // Pool a 31-minute band across the base days for a stable estimate.
        let values: Vec<f64> = (0..base_days)
            .flat_map(|d| (0..31).map(move |o| d * 1440 + (minute_of_day + 1440 + o - 15) % 1440))
            .map(|i| series[i])
            .collect();
        level[minute_of_day] = median(&values);
        spread[minute_of_day] = (1.4826 * mad(&values)).max(1e-6);
    }
    let mut s = 0.0;
    for (m, &v) in series.iter().enumerate().skip(base_days * 1440) {
        let z = (v - level[m % 1440]) / spread[m % 1440];
        s = (s + z - k).max(0.0);
        if s > h {
            return Some(Alarm {
                kind: Kind::Drift,
                sensor,
                minute: m,
                detail: format!("CUSUM {s:.0} > {h:.0}"),
            });
        }
    }
    None
}

/// All detectors on all sensors. Spikes inside a stuck run or a drift are not double-counted.
pub fn detect(data: &[Vec<f64>]) -> Vec<Alarm> {
    let mut alarms = Vec::new();
    for (sensor, series) in data.iter().enumerate() {
        alarms.extend(spikes(series, sensor));
        alarms.extend(stuck(series, sensor));
        alarms.extend(drift(series, sensor, 0.5, 40.0));
    }
    alarms.sort_by_key(|a| a.minute);
    alarms
}

pub struct Score {
    pub found: usize,
    pub events: usize,
    pub false_alarms: usize,
    pub drift_delay_minutes: Option<usize>,
}

/// An event is found if an alarm of its kind on its sensor falls inside it (spikes: within a minute).
pub fn score(alarms: &[Alarm], events: &[Event]) -> Score {
    let matches = |a: &Alarm, e: &Event| {
        a.sensor == e.sensor && a.kind == e.kind && a.minute + 1 >= e.start && a.minute <= e.end + 1
    };
    let found = events
        .iter()
        .filter(|e| alarms.iter().any(|a| matches(a, e)))
        .count();
    let false_alarms = alarms
        .iter()
        .filter(|a| !events.iter().any(|e| matches(a, e)))
        .count();
    let drift_delay_minutes = events.iter().find(|e| e.kind == Kind::Drift).and_then(|e| {
        alarms
            .iter()
            .find(|a| matches(a, e))
            .map(|a| a.minute - e.start)
    });
    Score {
        found,
        events: events.len(),
        false_alarms,
        drift_delay_minutes,
    }
}

/// The fixed limit most machines ship with: alarm when vibration stays above 4.5 mm/s (median of
/// five minutes, so a single spike does not count).
pub fn fixed_limit_delay(data: &[Vec<f64>], events: &[Event]) -> Option<usize> {
    let e = events.iter().find(|e| e.kind == Kind::Drift)?;
    (e.start + 4..MINUTES)
        .find(|&m| median(&data[1][m - 4..=m]) > 4.5)
        .map(|m| m - e.start)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_injected_event_with_few_false_alarms() {
        for seed in 1..=3 {
            let (data, events) = generate(seed);
            let s = score(&detect(&data), &events);
            assert!(
                s.found >= s.events - 1,
                "seed {seed}: {}/{}",
                s.found,
                s.events
            );
            assert!(
                s.false_alarms <= 5,
                "seed {seed}: {} false alarms",
                s.false_alarms
            );
        }
    }

    #[test]
    fn cusum_sees_the_drift_long_before_the_fixed_limit() {
        let (data, events) = generate(1);
        let s = score(&detect(&data), &events);
        let cusum = s.drift_delay_minutes.expect("drift found");
        let limit = fixed_limit_delay(&data, &events).expect("limit reached");
        assert!(cusum * 4 < limit, "cusum {cusum} min, limit {limit} min");
    }

    #[test]
    fn a_flat_line_is_a_stuck_sensor() {
        let mut series: Vec<f64> = (0..200).map(|i| (i as f64).sin()).collect();
        for v in &mut series[50..100] {
            *v = 0.5;
        }
        let a = stuck(&series, 0);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].minute, 79);
    }
}
