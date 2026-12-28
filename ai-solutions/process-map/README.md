# Process map from system logs (AI solution 64)

Ask how an invoice gets paid and you hear the procedure. The system's timestamps tell another story: some orders
are placed before anyone approved them, some invoices go round twice, and a third of all waiting happens in one
person's inbox. Drawing every path in the log gives a tangle nobody can read.

## How it works

1. For each case the events are put in order of time, and every pair of neighbouring steps is counted with the
   hours between them.
2. An arrow is drawn if at least 5% of cases take it and it is not just as often taken backwards, which is what
   mistyped times look like.
3. Loops of rework, one step back and forward again, are recognised separately and kept.
4. Rules of the business are checked case by case: approval before order, goods before payment, two different
   people, one payment.
5. Waiting time is added up per arrow, and compared between the people who do the next step.

## What the code guarantees (tests in `src/lib.rs`)

- Every reported case carries its number and the rule it breaks, so it can be opened and checked.
- With correct times, every planted deviation is found and nothing else is reported.
- A person is named as slow only with at least 20 cases on both sides and a wait more than twice as long.

## Run it

```sh
cargo run --release -p process-map             # 1,000 generated purchases
cargo run --release -p process-map -- log.csv  # your own log: case,activity,person,hours
cargo run --release -p process-map -- --eval   # forty logs with more and more wrong times
cargo test -p process-map                      # tests: no model, no network
```

## Measured

On 28 December 2026, ten generated logs of 1,000 purchases per row. A wrong time makes two events of a case change
places.

| Cases with a wrong time | Planted deviations found | Other cases reported | Paths in the raw log | Main arrows and loop drawn | Wrong arrows drawn |
| ----------------------- | ------------------------ | -------------------- | -------------------- | -------------------------- | ------------------ |
| 0%                      | 2,099 of 2,099           | 0                    | 9                    | 70 of 70                   | 0                  |
| 5%                      | 1,975 of 1,982           | 178                  | 19                   | 70 of 70                   | 0                  |
| 10%                     | 1,961 of 1,967           | 368                  | 20                   | 70 of 70                   | 0                  |
| 20%                     | 1,978 of 1,999           | 725                  | 21                   | 70 of 70                   | 11                 |

The "other cases" do break a rule according to the log. The log is wrong, which is itself worth knowing.

## Limits

- It is only as good as the timestamps. When 10% of cases have one wrong time, 368 of 2,329 reports are caused
  by the clock, not by people.
- Slow is not guilty: that person may get the hardest cases. The map starts a conversation and does not end one.
- Logs with people's names are personal data. Tell staff, and leave names out where they are not needed.

Synthetic data only: every company, person and number here is invented.
