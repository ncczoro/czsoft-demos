# Contradictions in company rules (AI solution 56)

A travel policy, an expense guide, a handbook and an FAQ, written over three years by four people, give four
answers to "until when must I hand in my receipts?". An assistant that searches these documents repeats
whichever it finds first. Contradictions have to be found before the assistant is switched on.

## How it works

1. The model reads one document at a time and copies the figure for each of twelve topics, with its sentence.
2. Code checks the sentence and the figure, and turns weeks into days and hours into minutes.
3. Code compares the figures of all documents. The model never sees two documents together.
4. A rule that names its own group, such as one office or interns, is listed separately as probably intended.

## What the code guarantees (tests in `src/lib.rs`)

- Both sentences are shown with document and date, so anyone can check in seconds.
- "Two weeks" and "14 days" are not a contradiction.
- Nothing is corrected automatically: which figure is right is for the owner to say.

## Run it

```sh
cargo run --release -p policy-conflicts            # the contradictions with both sentences
cargo run --release -p policy-conflicts -- --eval  # compared with what a person found
cargo test -p policy-conflicts                     # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with `qwen3:4b-instruct` on Ollama, seven invented documents, twelve topics, 88 seconds in all.

| What                                         | Result                           |
| -------------------------------------------- | -------------------------------- |
| Figures read rightly                         | 23 of 23                         |
| Contradictions found                         | 5 of 5, none false               |
| Rules for one group, recognised as such      | 2 (one office, interns)          |

The model also copied a limit for interns that the hand-made list had left out. It is a correct reading.

## Limits

- Only topics on the list, and only rules with a figure. "As soon as possible" against "at once" is not found.
- Seven short, invented documents. Long ones have to be cut into sections first.

Synthetic data only: every company, person and number here is invented.
