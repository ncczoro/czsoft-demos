# Contact centre staffing (AI solution 58)

Contacts times minutes divided by sixty looks like the number of people needed. It is not: customers do not
arrive evenly, so a team sized for the average leaves half of them waiting while the last hour of the evening
has too many people. Most small teams copy last week's roster, with last week's holiday and last week's outage
in it.

## How it works

1. The forecast combines the recent level of each weekday with its usual shape over the day. It takes the
   median, so one bad day does not count.
2. The Erlang C formula turns contacts and handling time into the fewest people that answer 80% within 20
   seconds and are busy at most 85% of the time.
3. Shifts are chosen one by one, each time the one that fills most of the gap per paid hour; those that turn out
   to be unnecessary are removed.
4. A simulation with random arrivals plays the finished plan, because a formula is only a promise.

## What the code guarantees (tests in `src/lib.rs`)

- Every half hour has at least the number of people the promise needs.
- One person fewer would break the promise or the limit on how busy people are.
- The formula agrees with the published Erlang tables and, within three points, with the simulation.

## Run it

```sh
cargo run --release -p contact-centre-staffing            # next Monday, hour by hour, with shifts
cargo run --release -p contact-centre-staffing -- --eval  # ten generated centres, four weeks each
cargo test -p contact-centre-staffing                     # tests: no model, no network
```

## Measured

On 28 December 2026, ten generated contact centres, each planned one week ahead for four weeks, and every day played
through with random arrivals.

| Staffing                             | Answered within 20 s | Hours on the phones a day |
| ------------------------------------ | -------------------- | ------------------------- |
| Average work plus 10%                | 49.7%                | 113                       |
| **This demo**                        | 80.1%                | 138                       |
| Same formula, contacts known already | 88.8%                | 141                       |

The forecast is off by 14.0%, copying last week by 18.2%. Covering the 138 hours takes 194 paid hours in eight-hour
shifts and 160 when four-hour shifts are allowed as well.

## Limits

- The forecast is off by 14%, so a single half hour can still go wrong. The promise holds over the month.
- Customers who hang up are not counted, so the need is slightly overstated.
- It does not know people's contracts, wishes or skills. Rosters with names need a solver such as Timefold and
  someone who knows the team.

Synthetic data only: every company, person and number here is invented.
