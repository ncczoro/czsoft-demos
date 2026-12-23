# Regular customers who have gone quiet (AI solution 20)

"No order in 90 days" is the usual churn rule, and it is wrong both ways: a café that orders every week is lost
long before 90 days, while a customer who buys every two months is flagged while still loyal. This demo judges
each customer against their own buying rhythm and lists who went quiet recently, by yearly value. No model.

## How it works

1. For each customer with at least three orders: the gaps between orders, their median (the usual rhythm) and
   mean.
2. If they still bought as usual, how likely is a silence this long? Gaps are modelled as a gamma distribution
   with shape 2 around the mean gap: the chance of a gap longer than t is (1 + 2t/m)·e^(−2t/m).
3. Below 2%, the customer has gone quiet. Those silent for at most 120 days (still worth a call) are listed by
   yearly value: 365 / mean gap × average order.

## What the code guarantees (tests in `src/lib.rs`)

- 40 days of silence is alarming for a weekly buyer and normal for a bimonthly one.
- Yearly value is rhythm × average order.
- On generated data: precision above 85%; frequent buyers who stopped 15–60 days ago are flagged far more often
  than by the 90-day rule; slow buyers who are still active are flagged less than by the 60-day rule.

## Run it

```sh
cargo run --release -p churn-risk   # the call list, and the comparison with fixed-day rules
cargo test -p churn-risk
```

## Measured

On 24 December 2026, 4,982 generated regular customers (rhythms of 5 to 60 days; a quarter stopped at some point):

| Rule                     | Flagged | Precision | Recall |
| ------------------------ | ------: | --------: | -----: |
| Own rhythm (chance < 2%) |   1,135 | **94.8%** |  87.8% |
| No order in 60 days      |   1,495 |     77.0% |  94.0% |
| No order in 90 days      |   1,217 |     90.0% |  89.4% |

Where the rhythm matters:

- Frequent buyers (every 15 days or less) who stopped 31–60 days ago: own rhythm flagged **84%**, the 90-day rule
  **0%**. Those who stopped 15–30 days ago: 57% against 0% (only 7 such customers, so treat it as indicative).
- Slow buyers (every 40 days or more) still active: own rhythm flagged **0.5%** of them, the 60-day rule 18.5%.
- 121 customers went quiet in the last 120 days; together they spent 2.7 billion đồng a year.

## Limits

- Needs three orders; newer customers need a different rule (see the "New" segment in solution 17).
- Seasonal buyers (Tết only) look quiet for eleven months. Measure their gaps year on year.
- A customer may have moved to buying through a colleague's account; the call is the way to find out.

Synthetic data only: all customers and orders are generated.
