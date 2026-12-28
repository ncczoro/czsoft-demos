# Memory for assistants (AI solution 83)

An assistant that talks with a customer for months needs a memory. The simple ways are to show it the last few
messages, which lose what was said in spring, or all of them, which cost more every day and mix the old address
with the new one. And when the customer asks to be forgotten, somebody has to find every sentence.

## How it works

1. The model copies lasting facts out of each message, word for word, into seven fixed topics such as address,
   budget or allergies.
2. Code checks that the words stand in the message and look right for the topic, and stores them with date and
   message number.
3. A new address closes the old one on that day. The old one stays in the past: "where did we deliver in March?"
4. For a question the model only names the topic. The answer comes from the table.

## What the code guarantees (tests in `src/lib.rs`)

- Every answer names the message it comes from.
- What nobody has said is "not known", never a guess.
- Forgetting a topic deletes it, past included. There is no copy in old conversations to search for.

## Run it

```sh
cargo run --release -p agent-memory                                      # reads the messages and shows what it remembers
cargo run --release -p agent-memory -- "Where did we deliver in March?"  # your own question
cargo run --release -p agent-memory -- --eval                            # 18 questions, compared with two usual ways
cargo test -p agent-memory                                               # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with qwen3:4b-instruct on a laptop: 26 messages from February to October, 18 questions. This is the
first run; nothing was changed after it.

| Way                             | Right of 18 |
| ------------------------------- | ----------- |
| **this memory**                 | **14**      |
| all messages for every question | 11          |
| the last eight messages         | 3           |

The four mistakes of the memory: neither message about the budget was recognised as one, which costs two questions; a
change to 18 people in spring was missed; and "Which number does the driver call?" was looked up under contact person
instead of phone. Reading all messages again fails elsewhere: at questions about the past, because the model answers with
what is true today or says that it does not know.

Reading the 26 messages took 42 seconds, once. After "delete my phone numbers" both of them, the old and the current
one, were gone, and the question for them was answered with "not known".

## Limits

- It remembers only the topics on the list. What does not fit stays in the conversation.
- One invented customer with 26 messages. Longer histories and several people per account need more care.
- Reading every message costs one small question each, so it is slower at writing and faster at answering.

Synthetic data only: every company, person and number here is invented.
