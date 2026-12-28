# Card fraud review queue (AI solution 66)

Fewer than one payment in a hundred is fraud, and a small team can look at perhaps a hundred cards a day.
Sorting by amount finds eight misused cards among them. A score without a reason does not help either: the
reviewer has to call the customer and say what looked odd.

## How it works

1. Each payment is compared with the customer's own habits over a day, a week and a month.
2. Each terminal carries the share of fraud reported there. A report counts only from a week after the payment,
   as in real life.
3. A logistic regression, trained on one week, turns twenty such figures into a chance of fraud.
4. The three figures that raised the chance most are shown as reasons.

## What the code guarantees (tests in `src/lib.rs`)

- Fraud that was not yet known on the day is never used; a test proves it.
- Cards already blocked do not take a place in the queue.
- Nothing is refused automatically. The list is for a person.

## Run it

```sh
cargo run --release -p fraud-review            # today's queue with reasons
cargo run --release -p fraud-review -- --eval  # five simulated banks, about 17 seconds
cargo test -p fraud-review                     # tests: no model, no network
```

## Measured

On 28 December 2026, five banks simulated by the rules of the
[fraud detection handbook](https://fraud-detection-handbook.github.io/fraud-detection-handbook/Chapter_3_GettingStarted/SimulatedDataset.html):
5,000 customers, 10,000 terminals, 140 days, 6.8 million payments in total, 0.82% fraud. Training on one week, a week
of delay, then a test week, as in the handbook.

| Order of review                                | AUC   | Average precision | Misused cards in 100 reviewed a day |
| ---------------------------------------------- | ----- | ----------------- | ----------------------------------- |
| Largest payments first                         | 0.637 | 0.229             | 8.4                                 |
| Logistic regression with the handbook's columns | 0.866 | 0.630             | 30.4                                |
| **This demo**, with habits added               | 0.869 | 0.672             | 31.2                                |
| Perfect knowledge                              | 1.000 | 1.000             | 43.3                                |

The handbook's own [published results](https://fraud-detection-handbook.github.io/fraud-detection-handbook/Chapter_3_GettingStarted/BaselineModeling.html):
logistic regression 0.871, 0.606 and 29.1; random forest 0.867, 0.658 and 28.7; XGBoost 0.862, 0.639 and 27.3. The
second row above repeats the first of these and lands close to it, which is the check that this simulator is the same
one. The random numbers differ, so small differences mean nothing.

## Limits

- The payments are simulated, with three kinds of fraud. Real fraudsters change their methods as soon as they
  are caught.
- The extra features about habits were chosen with these three kinds in mind.
- A customer flagged wrongly has a bad day. Watch how often each group of customers is stopped (see the bias
  audit demo).

Synthetic data only: every company, person and number here is invented.
