# EU AI Act triage (AI solution 92)

The AI Act of the European Union also concerns companies elsewhere, as soon as their system is used there. The
dates moved in July 2026: rules for high-risk uses now start in December 2027, those for chatbots and generated
pictures already apply. Ask a language model for the risk class and it answers with confidence, from an old
version of the law.

## How it works

1. The model answers small questions about the description: what is it for, does it talk with people, does it
   make pictures, where is it used?
2. Each answer comes with its reason, and the important ones are asked in two ways.
3. It never sees the law and never names a risk class. That is a table of 21 uses and a short function.
4. The result names the class, the article, the date and the duties.

## What the code guarantees (tests in `src/lib.rs`)

- When two readings disagree, there is no class but a question for a person.
- Changing the law means changing the table, not a prompt; every date carries its article.
- The exemption in Article 6(3) is never granted by the program, only pointed out with the condition that has to
  be documented.

## Run it

```sh
cargo run --release -p ai-act-triage                                                                          # four invented systems
cargo run --release -p ai-act-triage -- "A chatbot on our website answers questions about orders in France."  # your own description
cargo run --release -p ai-act-triage -- --eval                                                                # 24 systems, compared with asking for the class
cargo test -p ai-act-triage                                                                                   # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with qwen3:4b-instruct on a laptop. "To a person" means that the program names no class but asks
somebody to decide. The model on its own gave a reason first and then the class.

| Systems                          | Right    | To a person | Wrong | Model asked for the class: right | Wrong |
| -------------------------------- | -------- | ----------- | ----- | -------------------------------- | ----- |
| used while writing the questions | 13 of 14 | 1           | 0     | 7 of 14                          | 7     |
| written after they were finished | 4 of 10  | 6           | 0     | 6 of 10                          | 4     |

On new descriptions this small model is unsure more often than not, and then the program says so instead of guessing. The
model on its own calls the shop assistant and the invented radio voice high-risk and a forbidden mood camera merely
high-risk, always with the same confidence. A larger model may hand over less; that has not been measured.

## Limits

- It is a first sorting, not legal advice. Borderline cases are exactly those a lawyer should see.
- It believes the description. A sentence that is left out changes the result.
- Rules for general-purpose models and national laws are not included. State of the law: December 2026.

Synthetic data only: every company, person and number here is invented.
