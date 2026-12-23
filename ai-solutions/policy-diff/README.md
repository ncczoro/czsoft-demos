# What changed in the contract (AI solution 10)

A supplier sends "the same contract, updated for 2026". Reading both versions side by side takes an hour, and
the one sentence that matters (free delivery removed, a price-adjustment clause added) is easy to miss. This
demo lists every change and explains each one from our side.

## How it works

1. **Code finds the changes.** Clauses are matched by name, not number ("Điều 3. Thanh toán" stays the same
   clause if it becomes Điều 4). Inside a clause, a longest-common-subsequence diff finds sentences kept;
   removed and added sentences are paired as "changed" when they are similar (character trigrams).
2. **The model explains them.** For each change it writes one sentence and says whether it is better, worse or
   neutral for us. The schema has one required entry per change, so none can be skipped.
3. **Code checks the explanation.** A summary that mentions a number not in the change ("60 days" when the
   contract says 45) is flagged. If the answer is incomplete, every change is still listed, marked "read the
   text".

## What the code guarantees (tests in `src/lib.rs`)

- All eight changes between the sample versions are found, and unchanged clauses are not listed.
- Rewritten sentences are shown as one change, not as a removal plus an addition.
- Renumbering clauses is not a change.
- A summary with a number that is not in the change is flagged; an incomplete answer still lists every change.

## Run it

```sh
cargo run -p policy-diff -- --no-model   # the changes only, no model needed
cargo run -p policy-diff                 # with explanations; needs a model, see ../README.md#models
cargo run -p policy-diff -- --eval       # compare the effects with a reviewer's
cargo test -p policy-diff
```

## Measured

- Code, no model: **8 of 8** changes found, none invented.
- With qwen3:4b-instruct (Ollama) on 24 December 2026: summaries were accurate and no number was flagged, but
  only **5 of 8** better/worse/neutral labels agreed with ours. The model called the longer payment term (30 to
  45 days) worse for the buyer, labelled the new title year "better" while its own summary said neutral, and
  called the new confidentiality clause better where we said neutral (a fair call either way).
- The first run returned no explanations at all: under a JSON grammar the small model wrote an empty list. One
  required entry per change fixed that.

Read the labels as a first pass. The list of changes is the part to rely on; the judgement needs a larger model
(`CZAI_BACKEND=claude`) and, for contracts that matter, a person.

## Limits

- Text only, one sentence per change. Tables and annexes (phụ lục) need their own comparison.
- Moving a sentence to another clause shows as a removal and an addition.
- This is not legal advice: it tells a reviewer where to look.

Synthetic data only: both contracts and both companies are invented.
