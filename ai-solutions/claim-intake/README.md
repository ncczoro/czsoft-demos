# Insurance claim intake (AI solution 52)

A first message about a burst pipe or a stolen bicycle holds half of what the insurer needs. The rest is asked
for in three more letters over two weeks. A chatbot that answers "you are covered" is worse: that is a promise
the company may have to keep.

## How it works

1. The model copies policy number, day, cause, estimate and three yes-or-no facts, each with the customer's own
   words.
2. Code turns "on Saturday" or "last night" into a date. The small model got such dates wrong when asked.
3. Code looks up the policy and checks period, cover, deductible and the time limit for reporting.
4. The reply is built from fixed sentences and names exactly what is missing.

## What the code guarantees (tests in `src/lib.rs`)

- A fact without the customer's words behind it is asked for again, never filled in.
- The reply contains no promise to pay and no refusal.
- Injuries, doubts about cover and late reports always go to a claims handler.

## Run it

```sh
cargo run --release -p claim-intake                                                                       # four messages
cargo run --release -p claim-intake -- "My bike was stolen on Friday, policy HH-20418" --sent 2026-12-28  # your own message
cargo run --release -p claim-intake -- --eval                                                             # all twelve
cargo test -p claim-intake                                                                                # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with `qwen3:4b-instruct` on Ollama, 12 invented messages.

| What                         | Right    | Left open | Wrong |
| ---------------------------- | -------- | --------- | ----- |
| Policy, day, cause, estimate | 47 of 48 | 1         | 0     |
| Sent to the right place      | 11 of 12 |           | 1     |

In a first version the model worked out the dates itself and turned "Saturday" into a Friday. Since then it only copies
the customer's words and code finds the day.

## Limits

- Twelve invented messages in English. Real ones ramble more and arrive with photos.
- One of the twelve was sent to the customer with a needless question instead of straight to the assessor.
- Policies here have five simple rules. Real ones have pages of exceptions, which a person reads.

Synthetic data only: every company, person and number here is invented.
