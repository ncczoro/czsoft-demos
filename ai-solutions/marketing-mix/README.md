# Marketing mix model (AI solution 61)

Every advertising platform reports the sales it claims to have caused, and the claims add up to more than the
shop sold. Browsers and privacy laws have made following people from advert to purchase unreliable. Weekly
totals of spend and sales are always available, but comparing them directly misleads: budgets rise before the
busy season, adverts keep working for weeks, and each channel fills up.

## How it works

1. Sales are explained by trend, season, promotions and a curve per channel.
2. Each curve has a carry-over, the share of the effect left a week later, and a saturation point. Both are
   found by trying, channel by channel, what fits best.
3. Advertising cannot get a negative effect.
4. The model is fitted again on reshuffled errors to show how far each answer could move.
5. The same total budget is then moved to where the next unit of money brings most, by at most 30% per channel.

## What the code guarantees (tests in `src/lib.rs`)

- No channel is ever said to reduce sales.
- Channels whose spend moves together (correlation above 0.8) are reported as impossible to tell apart, with the
  test that would settle it.
- A suggested plan keeps the total budget and the 30% limit.

## Run it

```sh
cargo run --release -p marketing-mix            # no model needed
cargo run --release -p marketing-mix -- --eval  # 24 generated businesses
cargo test -p marketing-mix                     # tests: no model, no network
```

## Measured

On 28 December 2026, 24 generated businesses with four channels and three years of weekly data each. The new plan spends
the same total and moves no channel by more than 30%.

| Method           | Channel's share of sales off by | Truth inside the 80% interval | Advertising sales after moving the budget |
| ---------------- | ------------------------------- | ----------------------------- | ----------------------------------------- |
| Plain comparison | 5.4 points                      | -                             | −0.2%                                     |
| **This demo**    | 1.7 points                      | 69 of 96                      | +0.5%                                     |
| The truth known  | 0                               | -                             | +1.2%                                     |

The generated sales follow the same family of curves as the model, so real data will be harder. For real projects,
Meridian, Robyn and PyMC-Marketing do this with far more care; the demo shows the idea in one file.

## Limits

- The gain from moving the budget is small here: +0.5% of advertising sales, of a possible 1.2%. The value lies
  in stopping a wrong move.
- The intervals are a little too narrow: they contained the truth 69 times out of 96 instead of 77.
- Past data only suggests. A regional test, with advertising switched off in some places, is the proof.

Synthetic data only: every company, person and number here is invented.
