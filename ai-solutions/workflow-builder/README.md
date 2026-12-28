# Workflow builder (AI solution 87)

Small teams know exactly what they want: when this happens, tell those people. Automation tools can do it, but
the editor with its boxes and arrows stays closed, or one colleague builds everything. Assistants that build the
flow from a sentence are quick, and quietly turn "30 days late or more" into "more than 30 days late".

## How it works

1. The model fills in a form: one event from a list, up to two conditions, up to two actions.
2. What your words already decide, code settles: "30 or more" is "at least 30", a # is a channel, an address
   gets an e-mail.
3. Then it checks the form: does the field exist, and are the limits, names, channels and quoted words those of
   the request?
4. The form is tried on past events. If it never starts and exactly one small change mends that, code makes the
   change; other mistakes go back to the model, twice at most. After that a person builds it.
5. The checked form is written back in plain words with an example of what it would have done.

## What the code guarantees (tests in `src/lib.rs`)

- No receiver, channel or limit that does not stand in the request, and none that does is left out.
- The text you approve is written by code from the automation itself, not by the model.
- Nothing runs until somebody has approved it.

## Run it

```sh
cargo run --release -p workflow-builder                                                   # three requests with their dry runs
cargo run --release -p workflow-builder -- "When stock falls below 3, give Jonas a task"  # your own; team: Mia, Omar, Lena, Jonas
cargo run --release -p workflow-builder -- --eval                                         # 30 requests on 126 events
cargo test -p workflow-builder                                                            # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with qwen3:4b-instruct on a laptop. An automation is right when it does what was asked for on each of
126 events: it starts or stays quiet, and it reaches the right people.

| Requests                      | Number | Right | Left to a person | Wrong | First answer, unchecked: right | Wrong |
| ----------------------------- | ------ | ----- | ---------------- | ----- | ------------------------------ | ----- |
| used while writing the form   | 20     | 19    | 1                | 0     | 11                             | 9     |
| written after it was finished | 10     | 8     | 2                | 0     | 4                              | 6     |

The two left to a person: "completely out of stock", where the model wrote a limit of 0 that does not stand in the
request, and a question about bicycles, which it kept looking for in the topic instead of the message.

An early version with fewer checks let mistakes through that are easy to miss: "30 days late or more" became "more than 30",
"5 stars" became "more than 5 stars", which never happens, and "not about 'press'" became "about 'press'". That is why code
settles the comparison now.

## Limits

- The comparison comes from words the program knows, in English. For other wordings the model chooses, and only
  the dry run shows a mistake.
- An automation for something that has never happened yet goes to a person, because no past event would have
  started it.
- One event, two conditions, two actions. Loops, waiting and branches are left out.
- The events are invented. Connecting a real shop, mailbox and chat is the actual project.

Synthetic data only: every company, person and number here is invented.
