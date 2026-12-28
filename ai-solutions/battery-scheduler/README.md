# Battery planner (AI solution 80)

In much of Europe the price of electricity changes every hour or every quarter of an hour, and falls below zero
on sunny days. A battery with a fixed timer buys at the wrong moment, and one that only stores the own sun
stands empty all winter. Tools that promise "AI" for this seldom say what they saved compared with doing
nothing.

## How it works

1. Tomorrow's prices are published every afternoon; sun and use are forecasts you supply.
2. The program steps back from midnight and keeps, for each hour and level of charge, the cheapest way on.
3. Every move costs: losses on the way in and out, wear per kilowatt-hour, and grid fees on what is bought.
4. The result is a table with one line per hour, ready for the inverter.

## What the code guarantees (tests in `src/lib.rs`)

- The battery never goes below the reserve or above its power and size: tested on a thousand days.
- The day ends with at least as much charge as it began, so savings are not borrowed from tomorrow.
- When the price differences are too small, it stands still.

## Run it

```sh
cargo run --release -p battery-scheduler                                                   # one day, hour by hour
cargo run --release -p battery-scheduler -- --seed 3                                       # another day
cargo run --release -p battery-scheduler -- --eval                                         # a year against the usual settings
cargo run --release -p battery-scheduler -- --json | python3 battery-scheduler/compare.py  # 200 days against the lowest cost possible (SciPy)
cargo test -p battery-scheduler                                                            # tests: no model, no network
```

## Measured

On 28 December 2026 on an invented year of a shop with 12 kW of panels and a battery of 20 kWh and 5 kW (10% losses,
2 cents of wear per kWh, 11 cents of fees on what is bought). The plan knows the prices; its guess at the sun is off by
25% and at the use by 20%. Cost in euros:

| Season                      | No battery | Own sun first | Timer | This plan | If the forecast were right |
| --------------------------- | ---------- | ------------- | ----- | --------- | -------------------------- |
| winter, 91 days             | 1,366      | 1,365         | 1,309 | 1,302     | 1,293                      |
| spring and autumn, 182 days | 1,424      | 1,271         | 1,324 | 1,203     | 1,151                      |
| summer, 91 days             | 152        | 62            | 134   | -12       | -42                        |
| year                        | 2,941      | 2,699         | 2,767 | 2,493     | 2,402                      |

For 200 days the same task was given to a linear program, solved with HiGHS through SciPy 1.18. It may charge and
discharge at once, which no battery can, so it is a lower bound. Our plans cost 4.7 cents a day more on average and
13 cents at most: they move in steps of a tenth of the power. Planning a day takes 0.04 ms.

## Limits

- Prices, sun and use in the test are invented. Your own saving depends on your tariff.
- It plans in whole hours. The European exchange has set a price for every quarter of an hour since October
  2025; a tariff that follows it needs shorter steps.
- It plans one day at a time and does not save for a dear day after a cheap one.
- Feeding in is paid at the market price here. Many contracts pay less, or do not allow it.

Synthetic data only: every company, person and number here is invented.
