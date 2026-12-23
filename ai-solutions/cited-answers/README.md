# Answers with citations (AI solution 6)

Customers ask the same questions about warranty, returns and delivery every day. A chatbot that answers from
memory will sooner or later promise something the policy does not say. This demo answers only from the policy,
shows the passage each answer came from, and holds back any answer it cannot back with a real quote.

## How it works

1. The policy (`data/policy.md`) is split into passages at its `## 1.1 Title` headings.
2. BM25 keyword search, accent-insensitive, picks the three passages closest to the question. A short list of
   customer shorthand ("ship", "bh", "ck") adds the policy's own words. Questions that share nothing with the
   policy stop here, before any model call.
3. A language model answers from those three passages only, and cites each one it used: the passage id (the
   schema allows only the ids it was shown) and a quote.
4. Code shows the answer only if at least one quote is in its passage word for word. Otherwise the customer is
   told staff will reply, and the draft goes to staff.

## What the code guarantees (tests in `src/lib.rs`)

- An answer whose quote is not in the cited passage is never shown to the customer.
- A citation to a passage the model was not shown fails the schema and goes to staff.
- A question with no words in common with the policy never reaches the model.
- Search finds the right passage in the top three for every sample question, with no model.

## Run it

```sh
cargo run -p cited-answers -- --retrieval            # search only, no model needed
cargo run -p cited-answers -- --retrieval --verbose  # with scores per question
cargo run -p cited-answers                           # four sample questions; needs a model, see ../README.md#models
cargo run -p cited-answers -- --eval                 # all fifteen
cargo run -p cited-answers -- "Lắp máy giặt có mất phí không?"
cargo test -p cited-answers
```

## Measured

- Search, no model: the right passage was in the top three for **12 of 12** answerable questions, after adding
  the shorthand list ("phí ship" missed passage 3.1 before it).
- With qwen3:4b-instruct (Ollama) on 24 December 2026: **14 of 15** questions were answered from the right
  passage with a verified quote, or declined when the policy does not cover them. The miss was held for staff,
  not shown: the model answered the scratch-card question correctly but gave no usable quote. No wrong answer
  reached the customer.
- On the first run only 4 of 15 passed: the small model wrote passage text where the id belonged, and quoted
  the passage title. We then limited ids to the ones shown and accepted quotes that start with the title. These
  fifteen questions were used while building, so they are not a held-out test.

## Limits

- Keyword search misses paraphrases with no shared words. For larger policies add embeddings (for example
  bge-m3 through Ollama, or fastembed) and merge the two rankings.
- The threshold only stops questions with nothing in common with the policy. Off-topic questions that share a
  word ("nhân viên kỹ thuật") reach the model, which declines them.
- A verified quote proves the passage exists, not that the answer reads it correctly; staff should review
  answers flagged by customers.

Synthetic data only: the shop, its policy and the questions are invented.
