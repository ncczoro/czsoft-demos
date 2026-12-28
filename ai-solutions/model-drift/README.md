# Drift monitor (AI solution 94)

A model does not notice that a supplier now sends amounts in cents, or that customers from a new country have
arrived. Its answers stay confident and become wrong. Monitors exist, but with a fixed limit for every column
and every week: teams get an alarm every other week, and soon nobody reads them.

## How it works

1. It cuts every column of the old data into ten parts, or into its most frequent words, plus one for gaps and
   unknown values.
2. The stability index says how far this week's shares are from the old ones.
3. Ten thousand draws show how large the index gets by chance for this column and this many rows.
4. It rings above that limit and says what changed: middle value, new value or gaps.

## What the code guarantees (tests in `src/lib.rs`)

- You choose how often a false alarm is acceptable, for all columns together.
- Changes too small to matter are not reported, however large the week.
- It sees shares per column only; no row leaves your system.

## Run it

```sh
cargo run --release -p model-drift                                             # twelve weeks of invented loan requests
cargo run --release -p model-drift -- --eval                                   # false alarms and delays, 25 seconds
cargo run --release -p model-drift -- --json | python3 model-drift/compare.py  # 300 pairs of samples against SciPy
cargo test -p model-drift                                                      # tests: no model, no network
```

## Measured

On 28 December 2026 on invented data: 12 columns, learned from 20,000 rows, at most one false alarm in two years. In the
slow shift one column moves by half of its spread within ten weeks. Forty trials per line; a find counts only for the
right column. "Week" is the average of the finds.

| Rows a week | What happens                     | This monitor       | Index over 0.2     | Test at 5%         |
| ----------- | -------------------------------- | ------------------ | ------------------ | ------------------ |
| 100         | nothing: false alarms a year     | 0.7                | 13.3               | 17.9               |
| 100         | slow shift                       | 28 of 40, week 8.5 | 40 of 40, week 2.9 | 40 of 40, week 2.1 |
| 100         | thousandths in a third of rows   | 40 of 40, week 1.1 | 40 of 40, week 1.0 | 40 of 40, week 1.0 |
| 100         | gaps                             | 40 of 40, week 3.3 | 40 of 40, week 1.8 | 40 of 40, week 3.5 |
| 100         | new country                      | 40 of 40, week 3.0 | 40 of 40, week 2.2 | 40 of 40, week 3.1 |
| 1,000       | nothing: false alarms a year     | 0.3                | 0.0                | 19.6               |
| 1,000       | slow shift                       | 40 of 40, week 3.5 | 39 of 40, week 9.4 | 40 of 40, week 1.6 |
| 1,000       | gaps                             | 40 of 40, week 1.1 | 40 of 40, week 3.3 | 39 of 40, week 1.8 |
| 1,000       | new country                      | 40 of 40, week 1.0 | 40 of 40, week 4.0 | 39 of 40, week 3.2 |
| 10,000      | nothing: false alarms a year     | 0.0                | 0.0                | 14.6               |
| 10,000      | slow shift                       | 40 of 40, week 2.2 | 40 of 40, week 9.6 | 40 of 40, week 1.4 |
| 10,000      | gaps                             | 40 of 40, week 1.0 | 40 of 40, week 3.1 | 39 of 40, week 4.2 |
| 10,000      | new country                      | 40 of 40, week 1.0 | 40 of 40, week 4.0 | 39 of 40, week 3.3 |

The early finds of the other two rules at 100 rows are partly false alarms that happened to hit the right week: they
ring about every third or fourth week anyway. The distance and probability of the test (Kolmogorov and Smirnov) agree
with SciPy on 300 pairs of samples.

## Limits

- With 100 rows a week it finds a slow shift late or not at all: 28 of 40 within ten weeks.
- It looks at one column at a time. Two columns that only change together are not seen.
- Changed data is not yet a worse model. That takes outcomes, which often arrive months later.

Synthetic data only: every company, person and number here is invented.
