# Testing prompt changes before release (AI solution 46)

A prompt is code. A one-line change can fix three messages and break five others, and nobody notices until a
customer does. This demo keeps prompts as text files, runs every version on the same labelled messages, lists
each message that got worse, and decides whether a new version may replace the one in production.

## How it works

1. **The task** is the routing from [message-triage](../message-triage/): which team (delivery, returns, payment,
   technical, other) and whether the message is urgent. The model answers in JSON checked against a schema.
2. **The test set**: 40 hand-written messages. 24 come from message-triage and were written before the prompts
   (**held out**); 16 were written for this demo and read while writing the prompts (**dev**). Scores are shown
   for both, because a prompt tuned on its test messages always looks better on them.
3. **The prompts** live in `data/prompts/`: `v1.md` (two lines), `v2.md` (team definitions and an urgency rule),
   `v3.md` (v2 plus five examples). Each result records the prompt's fingerprint and the model.
4. **The gate**: a candidate may replace the version in production only if every answer is valid JSON, every
   urgent message is flagged (missing one is the costly mistake), and it gets no more messages wrong than it puts
   right. An exact McNemar test on the messages where the versions disagree says whether a gain is evidence or
   could be chance.
5. **The report** lists every message that got worse with what each version said, the messages every version gets
   wrong (often a label to re-check), and with `--out DIR` writes one JSON file per version to diff between runs.

## What the code guarantees (tests in `src/lib.rs`)

- Every request carries the schema; an answer that is not valid JSON counts as wrong, not as a crash.
- Scores count team, urgency, false alarms and the held-out share correctly.
- The McNemar p-value matches the binomial tail.
- A candidate that misses an urgent message is blocked even when its accuracy rises, and one that breaks more
  messages than it fixes is blocked even when there are too few messages to call it significant.

## Run it

```sh
cargo run --release -p prompt-eval                  # needs a model, see ../README.md#models
cargo run --release -p prompt-eval -- --out reports # also one JSON report per version
cargo test -p prompt-eval                           # no model needed
```

To try a change, edit or add a file in `data/prompts/`, add it to `prompts()`, and run again.

## Measured

On 24 December 2026 with `qwen3:4b-instruct` (Ollama, temperature 0); a second run gave the same answer on all
120 message-version pairs:

| Prompt | All right | Team right | Urgent flagged | False urgent | Held-out right | Dev right |
| --- | --- | --- | --- | --- | --- | --- |
| v1, two lines | 20 of 40 | 30 of 40 | 7 of 7 | 14 | 13 of 24 | 7 of 16 |
| v2, definitions | **37 of 40** | 39 of 40 | 7 of 7 | 2 | **23 of 24** | 14 of 16 |
| v3, v2 + examples | 35 of 40 | 38 of 40 | 7 of 7 | 4 | 21 of 24 | 14 of 16 |

- **v2 replacing v1: pass.** Better on 18 messages, worse on 1 (p < 0.001). The short prompt called 14 calm
  messages urgent.
- **v3 replacing v2: blocked.** Better on none, worse on 2. The examples hurt: after an example about a payment
  complaint that threatened the press, the model filed "LẦN THỨ 3 em nhắn rồi đó!!! đơn hàng đâu… báo công an"
  (a delivery complaint) under payment, and it called an error code on a washing machine urgent.
- **Wrong with every version**: a fridge that does not work the day after delivery, with a request to swap it
  (labelled returns, every version said technical), and an air conditioner dripping water (labelled not urgent,
  every version said urgent). Both labels are debatable; this list is where to start a review.
- The first gate only blocked regressions that were statistically significant, and it let v3 through (0 better,
  2 worse, p = 0.5). With 40 messages almost no regression is significant, so the rule is now "do not break more
  than you fix", and the p-value is reported, not used to decide.

## Limits

- 40 messages detect large changes only: a difference of two or three messages is not evidence either way. Add
  real messages (with personal data masked, see [pii-redactor](../pii-redactor/)) until each team and the urgent
  cases have dozens.
- Keep a held-out slice nobody reads while writing prompts, and refresh it: here v2 scored 23 of 24 on the
  held-out messages and 14 of 16 on the dev ones, the reverse of the usual gap, because the dev messages were
  written to be hard.
- At temperature 0 the local model repeated itself exactly. Claude does not accept a temperature setting on the
  current API version: run each candidate two or three times and count a message as right only if every run is.

Synthetic data only: every message is invented.
