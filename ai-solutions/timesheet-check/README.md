# Timesheet check (AI solution 35)

Factories and shops with shift work pay overtime every month, and two mistakes are common: hours that break the
legal limits go unnoticed until an inspection, and overtime is paid at one flat rate, without the weekend and
night premiums. This demo checks a month of timesheets against working-time rules and works out the pay multiplier
of every minute. No language model: these are rules, and code applies them exactly.

## Rules checked

As written in Vietnam's Labour Code 2019 (Bộ luật Lao động 2019, Điều 98, 105–107, 109, 111) and Decree 145/2020
(Nghị định 145/2020/NĐ-CP), as commonly applied. They are examples for a demo: check them against current law and
your contracts with your payroll provider.

| Rule                                 | Limit                                                        |
| ------------------------------------ | ------------------------------------------------------------ |
| Overtime on a working day            | at most 4 hours (half of 8), 12 hours worked in all          |
| Any day, including days off          | at most 12 hours worked                                      |
| Overtime in a month / a year         | at most 40 hours / 200 hours (300 in some sectors)           |
| Break                                | 30 minutes in 6 hours of work, 45 minutes for night shifts   |
| Between shifts                       | at least 12 hours                                            |
| Weekly rest                          | at least 24 hours in a row each week                         |

Pay multipliers, minute by minute: overtime 150% on a working day, 200% on a weekly day off, 300% on a public
holiday; night (22:00–06:00) +30%; night overtime a further 20% of the day's rate (so 200% on a working day,
210% after daytime overtime, 270% on a day off, 390% on a holiday).

## What the code guarantees (tests in `src/lib.rs`)

- Night hours across midnight; normal, overtime and night minutes split and priced as above.
- Every planted breach in a generated month is found, and nothing else.
- The flat-rate shortcut pays less than the rules.

## Run it

```sh
cargo run --release -p timesheet-check              # October 2026, seed 2026
cargo run --release -p timesheet-check -- --seed 1
cargo test -p timesheet-check
```

## Measured

On 24 December 2026, four generated Octobers (seeds 2026, 1, 2, 3): 30 people on day, evening and night shifts,
about 680 shifts, random overtime, and nine planted breaches (a 14-hour day, a month of 2.5-hour evenings, someone
near the yearly cap, an evening shift followed by an early start, a 20-minute night break, weekends worked every
week).

- **9 of 9** planted breaches found on every seed. Other breaches: none, except on seed 2, where the person working
  every weekend also crossed the yearly overtime cap, which is true.
- **Pay**: at an example wage of 30,000 đ an hour, the month's payroll by the rules is 176–178 million đ. Paying
  all overtime at 150% with no night premium pays **17.1–17.4 million đ less** (about 10%); a night-shift worker
  alone is short about 1.4 million đ a month.

The first generator gave night and evening workers Saturday overtime the morning after their shift, which broke
the 12-hour rest rule for a dozen people by accident. The checker was right; the generator was changed so the
planted breaches are the only ones.

## Limits

- Holidays are a list you configure (Tết and Hùng Kings' day move every year); the sample month has none, so the
  holiday rate is covered by tests only.
- Contracts, collective agreements and sector rules can be stricter than the law; put your numbers in the
  constants.
- Timesheets are only as good as the clock-in data; check missing punches before checking rules.

Synthetic data only: people, shifts and wages are generated.
