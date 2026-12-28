# A/B test reader (AI solution 62)

A team tries a new checkout page on half of its visitors and looks at the numbers every morning. After a few
days the new page is "95% significant", so they switch, and sales do not move. The usual test is only right when
looked at once, at the end; checked daily for six weeks it calls a winner in 30% of the tests in which nothing
changed. Lost tracking and uneven splits do the rest.

## How it works

1. First the split: if the visitors were not divided as planned, the test is reported as broken and nothing else
   is read.
2. Results are read only after whole weeks, because weekend visitors buy differently.
3. A mixture sequential test replaces the usual p-value. Its error rate holds however often somebody looks, and
   so does the interval shown for the change.
4. Until a worthwhile change could have been seen, the answer is "keep running", with an estimate of how many
   days are left.

## What the code guarantees (tests in `src/lib.rs`)

- On simulated tests with no difference, looked at every day for six weeks, a winner is called in at most 5% of
  them.
- A split that would happen by chance less than once in 1,000 tests stops the reading.
- No verdict comes before whole weeks have passed.

## Run it

```sh
cargo run --release -p ab-test-reader            # no model needed
cargo run --release -p ab-test-reader -- --eval  # 2,000 simulated tests for each of five situations
cargo test -p ab-test-reader                     # tests: no model, no network
```

## Measured

On 28 December 2026, 2,000 simulated tests per row, 6,000 visitors a day, 4% of them buying, up to 42 days, looked at
every day. "Peeking" stops at the first ordinary p-value below 0.05.

| Truth                               | Peeking: B wins | Peeking: A wins | Reader: use B | Reader: keep A | Reader: broken | Days |
| ----------------------------------- | --------------- | --------------- | ------------- | -------------- | -------------- | ---- |
| no difference                       | 13.9%           | 16.4%           | 0.5%          | 0.5%           | 0.9%           | 42   |
| B is 5% better                      | 82.0%           | 1.6%            | 32.3%         | 0.0%           | 0.9%           | 37   |
| B is 10% better                     | 99.7%           | 0.2%            | 96.0%         | 0.0%           | 0.8%           | 21   |
| B is 10% worse                      | 0.5%            | 99.5%           | 0.0%          | 98.0%          | 0.6%           | 19   |
| no difference, 3% of B not recorded | 13.7%           | 16.7%           | 0.1%          | 0.1%           | 99.8%          | 9    |

The tests that got no verdict were still running after six weeks. Peeking looks powerful in the second row; the first
row shows why it cannot be trusted.

## Limits

- Safe to look at daily costs time: a 5% improvement is confirmed in a third of the tests within six weeks. An
  ordinary test read once, at the planned end, needs fewer visitors.
- It compares two variants on one yes-or-no outcome. Revenue per visitor and several variants need other
  formulas.
- It cannot see effects that wear off, such as curiosity about anything new.

Synthetic data only: every company, person and number here is invented.
