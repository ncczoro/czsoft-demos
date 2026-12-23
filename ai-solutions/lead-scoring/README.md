# Lead scorecard (AI solution 16)

Sales teams call leads in the order they arrive, or by gut feeling. A score helps only if salespeople trust it,
and they trust what they can add up themselves. This demo learns a points scorecard from past deals: every
attribute value is worth whole points, and a lead's score is their sum.

## How it works

1. Each past lead is described by seven attributes: source, company size, the contact's role, industry, pages
   viewed, whether they replied to the first e-mail, whether they asked for a price. Each becomes yes/no columns.
2. A logistic regression learns how much each value changes the odds of winning the deal.
3. Weights become points, the way credit scorecards do it: 20 points double the odds. The first value of each
   attribute is 0 points, and a base makes the average lead score about 100.
4. Win rates per score band tell sales what a score means: call 140+ today, nurture below 80.

## What the code guarantees (tests in `src/lib.rs`)

- A score is exactly the base plus the points of its values.
- The learnt points follow the effects hidden in the generated data (a referral beats a cold list by more than
  20 points; asking for a price is worth 20 or more).
- Rounding to whole points keeps the ranking: AUC within 0.01 of the exact model, and above 0.75.

## Run it

```sh
cargo run --release -p lead-scoring    # the scorecard, win rate by score band, the top lead explained
cargo test -p lead-scoring
```

## Measured

On 24 December 2026, learnt from 4,000 generated past leads (657 won) and tested on 2,000 others:

- AUC **0.769** with whole points and 0.769 with the exact model: nothing lost by rounding.
- Win rate by band: below 80: 3.8% · 80–99: 9.9% · 100–119: 19.5% · 120–139: 27.6% · 140 and above: **52.2%**.
- The learnt card gives, for example, Referral +29, Cold list −22, Owner/director +29, Replied to first e-mail +28,
  Asked for a price +31.

## Limits

- The card learns from your past, including its habits: if you never called education leads, the card cannot
  know they would have bought. Leave a share of calls to low scores to keep learning.
- Attributes must be known when the lead arrives; "deal size" is not.
- Relearn each quarter and compare the new card with the old one before switching.

Synthetic data only: all leads are generated.
