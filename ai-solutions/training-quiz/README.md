# Training quiz maker (AI solution 74)

New colleagues get forty pages of rules and sign the last one. A quiz would show what stuck, but somebody has to
write it, and again after every change. Quizzes from a chat assistant look fine at first sight; then two options
are right, the answer is not in the document, or the correct option is simply the longest.

## How it works

1. The model writes questions section by section, each with four options and the sentence that proves the
   answer.
2. Code checks the proof, the numbers, double options, and whether the right answer gives itself away by its
   length. If the rule says "more than 5 litres", the answer "5 litres" is out.
3. Then the model takes the test with the document: it must choose exactly the marked answer.
4. And without the document: a question that is answered right again and again asks for common sense, not for
   the rules.

## What the code guarantees (tests in `src/lib.rs`)

- Every question that is kept quotes the sentence of the document it is about.
- Dropped questions are listed with the reason, so nothing disappears silently.
- The checks of proof and numbers need no model, so they can run again after every change of the document.

## Run it

```sh
cargo run --release -p training-quiz                  # a quiz about invented warehouse rules
cargo run --release -p training-quiz -- handbook.txt  # your own document
cargo run --release -p training-quiz -- --eval        # every question with its fate
cargo test -p training-quiz                           # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with qwen3:4b-instruct on a laptop: two questions about each of the eight sections of two invented
documents, in 15 minutes. For this table every question was compared with the document once more.

| Document                                  | Written | Kept | Wrong among the kept | Dropped | Wrong among the dropped |
| ----------------------------------------- | ------- | ---- | -------------------- | ------- | ----------------------- |
| rules of a warehouse, used while building | 16      | 6    | 0                    | 10      | 2                       |
| rules of a hotel, not used while building | 16      | 10   | 0                    | 6       | 0                       |

The two wrong ones: "What number of litres triggers the need to call the shift leader before handling a spill?" with the
answer "5", although the rule begins above 5 litres, and a question whose four options were "A", "B", "C" and "D". Both
checks were added after such questions had turned up in earlier runs.

Of the 14 others, 8 could be guessed: the model found the right option twice without the document. Three gave themselves
away by the length of the right answer, two proofs were copied with a changed hyphen or extra quotation marks, and one
answer was a number that the rule writes as a word.

## Limits

- The checks throw out half. Better thirty-two written and sixteen kept than one wrong one in front of forty
  people.
- It asks for facts. Whether somebody can put out a fire is not a matter of a quiz.
- The check on "more than 5 litres" knows English words only. With rules in another language somebody has to
  look out for this mistake.
- Somebody who knows the rules should read the quiz once before it goes out.

Synthetic data only: every company, person and number here is invented.
