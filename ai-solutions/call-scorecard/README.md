# Call scorecard (AI solution 57)

A team lead listens to one or two calls per agent and month and grades from memory. What goes wrong in the other
three hundred, such as reading out a balance before asking who is calling, comes to light with the first
complaint.

## How it works

1. Takes a transcript with speakers, as Whisper and similar tools produce.
2. The model looks for the line in which each of nine things happens and copies its words.
3. Code checks that the words are in that line, that the agent said them, and that the order is right.
4. Weights and critical points are a table in code. The model never gives a mark.

## What the code guarantees (tests in `src/lib.rs`)

- Every point that counts comes with a line number and the agent's own words.
- A yes without proof goes to the team lead and is not counted.
- Figures read out before the identity check are found by code, whatever the model says.

## Run it

```sh
cargo run --release -p call-scorecard              # three calls
cargo run --release -p call-scorecard -- call.txt  # your own transcript, lines starting with Agent: or Customer:
cargo run --release -p call-scorecard -- --eval    # all twelve
cargo test -p call-scorecard                       # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with `qwen3:4b-instruct` on Ollama, 12 invented calls, nine points each.

| Calls                                | Right    | To the team lead | Wrong | Key words alone |
| ------------------------------------ | -------- | ---------------- | ----- | --------------- |
| 8 used while writing the instructions | 63 of 72 | 3                | 6     | 56              |
| 4 written afterwards                 | 34 of 36 | 1                | 1     | 26              |

Account details given before the identity check: 3 of 3 found, no false alarm. A first version left this to the model
as well and found one of two.

## Limits

- The small model takes "I am sending it now" for a promise in two of twelve calls, and misses a repeated
  problem now and then.
- Invented calls in clean text. Real transcripts contain hearing mistakes.
- Monitoring staff needs a legal basis, and in many countries the works council's consent. Use it to coach, not
  to punish.

Synthetic data only: every company, person and number here is invented.
