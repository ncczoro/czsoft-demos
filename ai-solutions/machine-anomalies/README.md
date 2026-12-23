# Machine sensor anomalies (AI solution 23)

Machines already have sensors and alarm limits. The limits catch a failure when it has happened; the useful
signals come earlier and look different: a single bad reading, a slow creep, a sensor that stopped updating.
This demo runs three small detectors, one per kind of problem, on a week of readings per minute. No model.

## How it works

1. **Spikes.** Each reading against the 60 readings around it: robust z-score with the median and the median
   absolute deviation, so the spike does not hide itself by inflating the average. The spread is never taken
   below the sensor's own noise level (from minute-to-minute differences), so a flat window cannot make a
   tiny wobble look huge. |z| > 6 is an alarm.
2. **Slow drift (CUSUM).** The machine's normal level and spread for each minute of the day come from the first
   two days. From then on, readings above normal are summed (minus a small allowance of 0.5σ per minute);
   when the sum passes 40σ, the drift alarm fires. A wearing bearing shows up hours before it crosses a limit.
3. **Stuck sensor.** Thirty identical readings in a row on a sensor that normally wobbles.

## What the code guarantees (tests in `src/lib.rs`)

- On three generated weeks, all but at most one injected event are found, with at most five false alarms.
- CUSUM sees the bearing drift in under a quarter of the time the fixed 4.5 mm/s limit takes.
- A flat line of 30 readings raises exactly one stuck alarm, at its 30th minute.

## Run it

```sh
cargo run --release -p machine-anomalies   # the week's alarms and the drift comparison
cargo test -p machine-anomalies
```

## Measured

On 24 December 2026, one generated week (temperature, vibration and motor current per minute; the machine runs
06:00–22:00; 12 spikes, a two-hour frozen temperature sensor, and vibration creeping up from day 5):

- **13 of 14** events found (one spike missed), **0** alarms outside any event.
- Bearing wear started day 5 at 08:00. CUSUM alarmed after **3 h 41 min**; the fixed 4.5 mm/s limit was crossed
  (five-minute median) after **25 h 32 min**.
- The first version raised two false spikes just before the frozen sensor: the window was mostly identical
  values, so its spread was near zero. The noise-level floor fixed that.

## Limits

- The normal level is learnt from two days; a machine that changes product or speed needs its own baseline per
  mode.
- Thresholds (6σ, 40σ) trade early warning against false alarms; tune them on your own history of real faults.
- For many correlated sensors, multivariate methods (PCA residuals, isolation forest) find combinations no single
  sensor shows.

Synthetic data only: all readings are generated.
