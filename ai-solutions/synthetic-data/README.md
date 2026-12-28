# Synthetic data (AI solution 95)

A supplier builds a forecast, a new colleague needs a test system, a team wants to try a tool. All of them need
data, and the easiest way is to pass on the real table with the names removed. But age, postcode and three
purchases are often enough to recognise somebody. Random numbers are safe and useless: nothing in them hangs
together.

## How it works

1. It learns how each column is spread, and how strongly each pair of columns moves together.
2. The column a model will have to predict is learned group by group, so differences between the groups survive.
3. New rows are drawn from that description. Rows that break a rule of yours are drawn again.
4. Then it attacks its own work: is a made row closer to a person it learned from than to one it never saw?

## What the code guarantees (tests in `src/lib.rs`)

- Words that fewer than ten people share are never written into the new table.
- The highest and lowest values are averages of several people, not the richest and the oldest.
- Half of the people are held back from learning, so the test for leaks has something honest to compare with.

## Run it

```sh
cargo run --release -p synthetic-data                                                 # ten new rows of an invented customer table
cargo run --release -p synthetic-data -- --rows 1000 --data people.csv --target left  # your own table with a header line
cargo run --release -p synthetic-data -- --eval                                       # is it useful, does it leak?
cargo run --release -p synthetic-data -- --eval --data adult.csv                      # the same with a public census table
cargo test -p synthetic-data                                                          # tests: no model, no network
```

## Measured

On 28 December 2026. Half of the people were used to learn from, the other half never. "Use" is the area under the
curve of a logistic regression that was trained on the table and ranks the unseen real people.

UCI Adult, 5,000 and 5,000 people, 15 columns:

| Table                    | Use       | Closer to people it knows (50% = no trace) |
| ------------------------ | --------- | ------------------------------------------ |
| the real rows            | 0.896     | 100%                                       |
| **made by this program** | **0.884** | **51.1%**                                  |
| columns shuffled         | 0.315     | 50.9%                                      |
| real rows blurred by 3%  | 0.896     | 99.3%                                      |

An invented customer table, 4,000 and 4,000 people, 7 columns:

| Table                    | Use       | Closer to people it knows | Same as one it knows | Same as one never seen |
| ------------------------ | --------- | ------------------------- | -------------------- | ---------------------- |
| the real rows            | 0.814     | 98.3%                     | 4,000                | 139                    |
| **made by this program** | **0.814** | **49.9%**                 | 12                   | 10                     |
| columns shuffled         | 0.487     | 50.5%                     | 1                    | 0                      |
| real rows blurred by 3%  | 0.814     | 92.6%                     | 0                    | 0                      |

Twelve made customers equal a real one, and ten equal a customer the program has never seen: in a small table with
round numbers that is chance. Learning and making 5,000 rows took between 0.2 and
1 second, depending on what else the machine was doing.

To repeat the first table, download `adult.data` from UCI and put a line with the column names in front.

## Limits

- The test finds copies and near copies. It is no mathematical proof of privacy, as differential privacy would
  be.
- Pairs of columns are kept, patterns of three or more only as far as the groups carry them.
- One row per person. Several linked tables or series over time need more.

Synthetic data only: every company, person and number here is invented.
