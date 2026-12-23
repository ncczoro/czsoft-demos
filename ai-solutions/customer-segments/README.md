# Customer segments with an action each (AI solution 17)

"Send a promotion to all customers" spends the same on a champion who would buy anyway and on someone who left a
year ago. This demo groups customers by three numbers every shop has and names each group with what to do about
it. No language model.

## How it works

1. **RFM.** For each customer: days since the last order (recency), orders in the last 12 months (frequency),
   spend in the last 12 months (monetary). Log-scaled, then standardised.
2. **Groups.** k-means for k = 3 to 7, best of three starts each; the silhouette score (estimated on a sample of
   1,500) picks k.
3. **Names.** From where each group's centre sits: bought recently and often → Loyal (the one with the most
   orders → Champions); recently but rarely → New; often but not lately → At risk; neither → Hibernating, or
   Lapsed big spenders if they spent a lot. Each name comes with an action.

## What the code guarantees (tests in `src/lib.rs`)

- Names follow the centre's position, and only one segment is called Champions.
- On 2,000 generated customers from five personas, four to six segments are found with over 80% purity,
  including Champions, Loyal, New, At risk and Hibernating.
- Every customer is in exactly one segment.

## Run it

```sh
cargo run --release -p customer-segments                       # 5,000 generated customers
cargo run --release -p customer-segments -- --customers 20000
cargo test -p customer-segments
```

## Measured

On 24 December 2026, 5,000 generated customers: silhouette chose **5 segments** (0.61), purity **99.5%** against
the five personas. Champions are 9.6% of customers and 57.4% of revenue; Hibernating are 35.2% of customers and
3.3% of revenue; At risk (median 145 days since their last order, 7 orders a year) hold 15.7% of revenue, the
segment worth a phone call this week. With 2,000 customers: 5 segments, 99.7%.

Generated personas are cleanly separated; real customers blur into each other, so expect lower silhouettes and
segments that need a person to name them.

## Limits

- RFM ignores what people buy. Add category shares as features for "who buys baby products" style segments.
- Seasonal shops (Tết gifts) need recency measured against the season, not the calendar.
- Re-run monthly and track who moves between segments: a Loyal customer turning At risk is the signal.

Synthetic data only: all customers are generated.
