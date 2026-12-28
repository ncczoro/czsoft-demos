# Delivery route planner (AI solution 63)

A shop with eight vans plans tomorrow's round by sending each van to the nearest customer that is left. It
works, and costs hours of driving a day: the last customers of each route lie far apart, and time windows force
long waits. Asking a language model for a better plan gives routes that look right and miss an appointment.

## How it works

1. The first plan sends each van to the nearest customer it can still reach in time.
2. Then, thousands of times a second, a few neighbouring stops are taken out of their routes and put back where
   they cost least (the SISR method).
3. A worse plan is sometimes accepted early on and rarely later, so the search does not get stuck.
4. Emptying a van completely counts most, then driving time.
5. A separate check replays the finished plan: every stop once, every window kept, no van overloaded.

## What the code guarantees (tests in `src/lib.rs`)

- A plan that misses a time window, overloads a van or forgets a stop is refused by the check, whatever the
  search did.
- A stop that no van can reach in time is named instead of being dropped.
- The same input and seed give the same plan.

## Run it

```sh
cargo run --release -p route-planner                             # a day with 40 shops
cargo run --release -p route-planner -- --eval                   # generated days with 40, 80 and 160 stops
cargo run --release -p route-planner -- r101.txt --steps 150000  # a problem in Solomon's format
cargo test -p route-planner                                      # tests: no model, no network
```

## Measured

On 28 December 2026, on an Apple M-series laptop, one core per problem.

**Public benchmark.** The 56 problems of Solomon (1987) with 100 customers each, 150,000 steps, at most 3.1 seconds
per problem. The best plans known were collected over decades by many research groups.

|                                                  | Problems                                        |
| ------------------------------------------------ | ----------------------------------------------- |
| As few vans as the best plan known               | 34 of 56, on average 0.36% longer (worst 3.28%) |
| of which exactly the best distance known         | 21, among them all 17 with clustered customers  |
| One van more than the best plan known            | 22, driving 5.5% less on average (0.2 to 13.7%) |

The problem files come from [ed-lam/bpc-vrptw](https://github.com/ed-lam/bpc-vrptw/tree/master/instances/solomon), the
best values from SINTEF's table; `compare.py` sets them beside the plans. Neither is copied into this repository.

**Generated days**, average of six, against sending each van to the nearest customer it can reach in time:

| Stops | Vans         | Driving         | Time to plan |
| ----- | ------------ | --------------- | ------------ |
| 40    | 7.2 → 6.7    | −39%            | 0.2 s        |
| 80    | 12.5 → 11.8  | −35%            | 0.3 s        |
| 160   | 24.7 → 23.8  | −30%            | 0.4 s        |

## Limits

- In 22 of the 56 public problems it needs one van more than the best plan known, though it then drives 5.5%
  less on average.
- Driving times are straight lines at a fixed speed. A real project takes them from a road network such as OSRM.
- One depot, equal vans and no driver breaks. Larger fleets with many rules are better served by VROOM or
  Timefold.

Synthetic data only: every company, person and number here is invented.
