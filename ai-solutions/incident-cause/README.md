# Incident cause finder (AI solution 78)

Three services report errors, eleven things were changed since the morning, and the phone does not stop. Most
outages come from a change, so the newest one gets undone first. If it was not that one, a quarter of an hour is
gone. Language models write convincing explanations, sometimes with a server and a time that nobody has seen.

## How it works

1. Every change before the first error gets points: how recent it is, and whether the failing services depend on
   the changed one.
2. Something that all failing services use explains more than something only one of them uses.
3. More points if the error message mentions what the change touched.
4. A language model picks among the first three and writes three sentences: what fails, why, what to do first.

## What the code guarantees (tests in `src/lib.rs`)

- Every number, time and service in the report stands in the events. A sentence that says more is replaced by a
  plain one.
- The reasons for each place in the ranking are shown and can be checked in seconds.
- Nothing is undone automatically. A person decides.

## Run it

```sh
cargo run --release -p incident-cause                 # one outage: events, ranking, report
cargo run --release -p incident-cause -- --seed 3     # another one
cargo run --release -p incident-cause -- --reports 6  # six reports
cargo run --release -p incident-cause -- --eval       # 2,000 outages; no model
cargo test -p incident-cause                          # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026. An invented shop with 18 services; each outage has one harmful change among harmless ones, some of
them newer than the culprit.

| 2,000 outages        | Harmful change first | Among the first three |
| -------------------- | -------------------- | --------------------- |
| **this ranking**     | **83.9%**            | **96.2%**             |
| newest change first  | 51.0%                | -                     |

Six reports with qwen3:4b-instruct: the model named the harmful change in all six, which was also the first in
the ranking each time. 2 of its 18 sentences said more than the events and were replaced by plain ones.

## Limits

- The outages are invented, with one harmful change each. Real ones have two causes, or none that anybody wrote
  down.
- It needs a list of changes and a map of who calls whom. Many companies have neither in one place.
- Outages without a change, such as a full disk or an attack, need other tools.

Synthetic data only: every company, person and number here is invented.
