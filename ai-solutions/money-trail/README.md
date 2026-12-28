# Money trail investigator (AI solution 65)

The usual rule warns about every payment above a limit. People who hide money know the limit: they split cash
into sums just below it, send it round in circles, or pay others to pass it on. The rule misses many of them and
produces thousands of warnings about people who sold a car.

## How it works

1. Split cash: at least four deposits of 70 to 100% of the limit within ten days, and never one above it. A busy
   shop also pays in more.
2. Circles: chains of up to six transfers that return to their start, each later than the last, each passing on
   80 to 100%, all within two weeks.
3. Passing on: at least three times, from at least three senders, most of what came in left again within two
   days.
4. Every finding is the list of transfers that prove it, in order of time.

## What the code guarantees (tests in `src/lib.rs`)

- A finding contains only transfers that exist, in the order they happened.
- A loan that is paid back between two people is not reported as a circle.
- Nobody is blocked. A trained person decides whether to report.

## Run it

```sh
cargo run --release -p money-trail            # one generated bank with six rings
cargo run --release -p money-trail -- --eval  # ten banks with 30 rings each
cargo test -p money-trail                     # tests: no model, no network
```

## Measured

On 28 December 2026, ten generated banks with 5,200 accounts, about 110,000 transfers in 60 days and 30 planted rings
each. The thresholds were set on other generated banks. Searching one bank takes 0.01 seconds.

| Pattern                        | Found      |
| ------------------------------ | ---------- |
| Cash split under the limit     | 100 of 100 |
| Money that came back           | 100 of 100 |
| Account that only passes it on | 93 of 100  |

292 findings, none of them innocent. The generated banks contain what usually causes false alarms: shops that pay in
their takings, club treasurers who collect and pay on, loans between friends, cars sold for cash.

The usual rule, "10,000 or more", names 4,055 accounts and has 164 of the 300 rings completely on its list.

## Limits

- The rings were planted by the same author who wrote the search, so real ones will be found less often. No
  innocent finding in 52,000 accounts is too good to be true in a real bank.
- The search looks for three patterns only, and whoever reads this page can avoid them. Banks combine many and
  change them.
- Rules on reporting differ by country. The limit of 10,000 is an example.

Synthetic data only: every company, person and number here is invented.
