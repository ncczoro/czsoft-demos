# Security questionnaire answers (AI solution 55)

Every larger customer sends a spreadsheet with two hundred questions about security, privacy and insurance.
Ninety per cent were answered last month for someone else. A model that drafts answers freely will sooner or
later confirm a certificate the company does not have, and the customer will put it into the contract.

## How it works

1. The model gives the usual technical terms for the question, and search uses them to find six approved
   answers.
2. The model names the one that settles exactly what is asked, or none.
3. What is sent is the approved text, unchanged.
4. Code refuses an answer if the question names a standard, such as ISO 27001, that the answer does not mention.
5. Unanswered questions go to the owner of the subject; answers older than a year are confirmed first.

## What the code guarantees (tests in `src/lib.rs`)

- No sentence written by a model ever reaches the customer.
- A certificate nobody mentioned in an approved answer is never confirmed.
- Every answer carries the name of its owner and the day it was approved.

## Run it

```sh
cargo run --release -p questionnaire-answers                                # six questions
cargo run --release -p questionnaire-answers -- "Do you back up our data?"  # your own question
cargo run --release -p questionnaire-answers -- --search                    # what search finds without a model
cargo run --release -p questionnaire-answers -- --eval                      # all thirty questions
cargo test -p questionnaire-answers                                         # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with `qwen3:4b-instruct` on Ollama, 30 invented questions against 22 approved answers, about six
seconds per question.

|                              | This demo                  | Search alone, best hit     |
| ---------------------------- | -------------------------- | -------------------------- |
| 20 questions with an answer  | 20 right                   | 3 right                    |
| 10 questions without one     | 9 to a person, 1 wrong     | 10 wrong                   |

## Limits

- One of ten questions without an approved answer got one anyway: asked about two-step sign-in for customers, it
  sent the answer about staff. A person should read the finished sheet.
- The library holds 22 answers. With thousands, search matters more than the model.

Synthetic data only: every company, person and number here is invented.
