# Contract renewal calendar (AI solution 51)

Software, cleaning, leases and insurance renew by themselves unless someone writes in time. The deadline is
never printed: it follows from a start date on page one, a term on page three and a notice period on page seven,
changed once by an amendment. Asked for the date directly, a small model got 2 of 14 contracts right.

## How it works

1. The model copies four things: start, first term, renewal and notice period, each with its sentence.
2. Code checks that the sentence is in the contract and that the date or number is in the sentence, in figures
   or in words.
3. Code does the calendar work: month ends, leap years, and the next deadline that has not passed yet.
4. Contracts that end by themselves or can be left at any time are told apart from those with a deadline.

## What the code guarantees (tests in `src/lib.rs`)

- A date or number that is not in the quoted sentence is refused, and the contract goes to a person.
- The model never computes a date.
- A contract that renews without a stated notice period is reported, never guessed.

## Run it

```sh
cargo run --release -p contract-renewals                                     # six contracts, most urgent first
cargo run --release -p contract-renewals -- contract.txt --today 2027-01-15  # your own contract
cargo run --release -p contract-renewals -- --eval                           # 14 contracts, and the model asked directly
cargo test -p contract-renewals                                              # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with `qwen3:4b-instruct` on Ollama, 14 invented contracts in the styles of several countries. The
right answers were computed by a separate program.

| Method                         | Right | Left to a person | Wrong |
| ------------------------------ | ----- | ---------------- | ----- |
| **This demo**                  | 11    | 3                | 0     |
| Model asked for the date       | 2     | 0                | 12    |

One of the 14 hides its notice period in terms that are not attached. Leaving that one to a person is the right answer.

## Limits

- Three of the 14 contracts went to a person. One of them does have a deadline that a person would find.
- The day is counted from the end of the term. Laws and contracts can count differently, for example from the
  day the letter arrives, so plan a margin.
- Contracts in English only, as text. Scans need text recognition first.

Synthetic data only: every company, person and number here is invented.
