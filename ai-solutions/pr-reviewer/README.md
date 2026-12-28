# Code change reviewer (AI solution 75)

A small team merges twenty changes a week, and each should be read by a second person who has no time. Tools
that let a model review the change find something every time: a comment is missing, a name could be better, this
might be empty. After a week nobody reads the remarks any more, not even the one about the unpaid order that
gets shipped.

## How it works

1. Fixed rules come first: passwords in the code, unfinished merges, switched-off certificate checks, tests that
   skip all others.
2. Then six small questions per block, each about one kind of mistake: input in a query, something left open, a
   wrong condition, an empty value, one too far, the wrong name.
3. A remark must point at a line the change has added.
4. Two questions about each remark follow: does it object to anything at all, and is the colleague right, with
   which input? What fails is never shown.

## What the code guarantees (tests in `src/lib.rs`)

- At most one remark per block, always with file and line.
- Remarks about lines the change has not touched are thrown out by code.
- It approves nothing and blocks nothing by itself. People decide.

## Run it

```sh
cargo run --release -p pr-reviewer                 # four sample changes
cargo run --release -p pr-reviewer -- change.diff  # your own diff
cargo run --release -p pr-reviewer -- -            # from a pipe: git diff main | …
cargo run --release -p pr-reviewer -- --eval       # all samples, compared with one question for everything
cargo test -p pr-reviewer                          # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with qwen3:4b-instruct on a laptop: 28 short changes in nine programming languages, 16 of them with one
planted mistake.

| Changes                          | Asked with                       | Mistakes found | Remarks beside the point | Good changes left alone |
| -------------------------------- | -------------------------------- | -------------- | ------------------------ | ----------------------- |
| used while writing the questions | **six questions, second look**   | 6 of 8         | 1                        | 5 of 6                  |
|                                  | one question for everything      | 8 of 8         | 22                       | 0 of 6                  |
| written after they were finished | **six questions, second look**   | 5 of 8         | 0                        | 6 of 6                  |
|                                  | one question for everything      | 8 of 8         | 14                       | 0 of 6                  |

One question for everything finds every mistake, and an objection to every good change as well. Which of its remarks counts
is left to the reader.

Among the new changes this reviewer missed three: seconds taken for milliseconds, a discount that goes to the wrong
customers, and a loop that charges a card three times. Nothing in its answer says so.

## Limits

- It sees one block at a time. Mistakes that need two files side by side stay hidden.
- Silence is no proof: on the unseen samples a small local model missed 3 of 8.
- The samples are short and invented. Try it on your own last fifty bugs before you rely on it.

Synthetic data only: every company, person and number here is invented.
