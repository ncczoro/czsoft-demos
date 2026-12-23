# Daily demand forecast that knows Tết (AI solution 21)

Ordering, staffing and cash planning all start from "how much will we sell each day". Most shops use last week or
the same week last year. Both break around Tết: the lunar new year moves between 21 January and 20 February, so
last year's rush lands in the wrong weeks. This demo forecasts from trend and weekdays, then reshapes the days
around Tết with the effect learnt from earlier years. No language model.

## How it works

1. **Trend × weekday.** From days not affected by Tết: weekday factors from the last 26 weeks, a straight-line
   trend through the last year of weekday-adjusted sales.
2. **Tết calendar.** For each day from 25 days before to 12 days after mùng 1, the average ratio of actual
   sales to the trend × weekday forecast in earlier years, aligned on each year's Tết date (2023-01-22,
   2024-02-10, 2025-01-29, 2026-02-17, 2027-02-06).
3. **Forecast** = trend × weekday × Tết multiplier for that day.
4. **Baselines** for comparison: same weekday last week, same weekday 52 weeks earlier.

## What the code guarantees (tests in `src/lib.rs`)

- Days are counted from the right Tết (7 days before 2026's is 10 February).
- Around Tết, the calendar method has under 15% daily error and less than half the error of both last year and
  trend × weekday.
- Away from Tết, trend × weekday beats last week.

## Run it

```sh
cargo run --release -p demand-forecast   # both test windows and the days around Tết 2026
cargo test -p demand-forecast
```

## Measured

On 24 December 2026, generated daily sales from 2023 (trend, weekdays, Tết, promotions, noise), forecasting a
window the methods had not seen:

| Window, horizon                | Last week | Last year | Trend × weekday | With Tết calendar |
| ------------------------------ | --------: | --------: | --------------: | ----------------: |
| 20 Jan – 10 Mar 2026, 50 days  |     84.7% |    104.8% |           86.4% |         **11.2%** |
| 1 Jun – 31 Jul 2026, 61 days   |      9.0% |     12.7% |        **8.4%** |              8.4% |

Daily error is MAPE. The baselines' errors around Tết are inflated by the near-closed days (about 100 units sold
against forecasts near 2,000), which is exactly the mistake that leaves a shop overstocked on mùng 1. Over the
whole Tết window the calendar method's total was off by +0.3%, the others by about −20%.

The generated shop follows the same Tết shape every year; real shops vary more, so expect larger errors. Three
past Tết seasons were enough here.

## Limits

- Promotions are noise to this model. Planned promotions should be added as known multipliers.
- New products have no history; forecast them by category.
- For many products at once, the same structure fits in a database query; libraries such as Prophet (Python) do
  this with holiday effects built in.

Synthetic data only: all sales are generated.
