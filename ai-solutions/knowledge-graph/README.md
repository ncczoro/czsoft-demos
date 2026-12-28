# Questions across many documents (AI solution 54)

Search finds the note in which something stands. It does not find what follows from five of them. Who is hit
when a supplier fails is known to one colleague in purchasing, one in production and one in sales, each of whom
holds one link of the chain.

## How it works

1. The model lists the names in each note and says what each is: plant, part, product, customer.
2. Code pairs up names that stand in one sentence and could belong together, so no pair is forgotten.
3. For each pair the model answers one small question: does this sentence say so, yes or no?
4. Code walks the graph. For a question the model only picks the starting point and the kind of thing asked for.

## What the code guarantees (tests in `src/lib.rs`)

- Every answer shows its path and the number of the note behind each step.
- A name that is not in the notes cannot get into the graph.
- The answer comes from the graph, so the same facts always give the same answer.

## Run it

```sh
cargo run --release -p knowledge-graph                                       # four questions
cargo run --release -p knowledge-graph -- "Who depends on the Osaka plant?"  # your own question about the notes
cargo run --release -p knowledge-graph -- --eval                             # twelve questions, compared with search
cargo test -p knowledge-graph                                                # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with `qwen3:4b-instruct` on Ollama: 18 invented notes of a bicycle maker, 12 questions, 166 seconds.

| Facts to join | Graph    | Search, then read |
| ------------- | -------- | ----------------- |
| 1             | 2 of 3   | 2 of 3            |
| 2             | 3 of 3   | 1 of 3            |
| 3             | 4 of 4   | 1 of 4            |
| 4             | 2 of 2   | 0 of 2            |
| All           | 11 of 12 | 4 of 12           |

An answer counts only if every name is there and none too many. In a first version the model wrote down whole facts by
itself: 22 of 25 were right, with three wrong ones, and the graph answered 7 questions. Many small yes-or-no questions
suit a small model better than one large one.

## Limits

- Two names have to stand in one sentence. "They also run a site there" is lost.
- One wrong fact is enough for a wrong answer: here the plain word "frames" was taken for a product.
- The six kinds of things and five relations are fixed in code. Another business needs its own.

Synthetic data only: every company, person and number here is invented.
