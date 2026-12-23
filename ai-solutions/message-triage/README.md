# Route customer messages (AI solution 11)

Messages arrive on Zalo, Facebook and the website, all into one inbox. Someone reads each one and forwards it
to delivery, returns, payments or technical support, and the angry ones wait in line with the rest. This demo
routes messages in under a millisecond with no language model, and flags the urgent ones with the reason.

## How it works

1. **Features.** Words with accents removed and chat shorthand expanded ("ko" → không, "dc" → được, "ck" →
   chuyển khoản, "sp" → sản phẩm), plus pairs of neighbouring words.
2. **Team.** A Naive Bayes classifier trained on 1,500 generated messages picks one of five teams. Below 60%
   probability a person routes the message.
3. **Urgency, by rule.** Threats to go public or call the police, safety words (bốc khói, chập điện), "lần thứ 3",
   capitals and "!!!". Rules, not a model, because urgent messages are rare and every flag must say why. In
   messages typed without accents the rules match without accents too, accepting that "gap" may be "gặp"
   rather than "gấp": a false alarm costs less than a missed one.

## What the code guarantees (tests in `src/lib.rs`)

- "ko nhận dc sp" and "không nhận được sản phẩm" give the same features.
- At least 450 of 500 generated test messages are routed right (from a different seed than training).
- At most four of the 24 hand-written messages are routed confidently to the wrong team.
- Every urgent hand-written message is flagged, no calm one is, and each flag names its words.

## Run it

```sh
cargo run -p message-triage                       # both test sets, table of the hand-written one
cargo run -p message-triage -- --verbose          # also the words that weigh most for each team
cargo run -p message-triage -- "máy lạnh chảy nước, gấp giúp em"
cargo test -p message-triage
```

## Measured

On 24 December 2026, trained on 1,500 generated messages:

- Generated test set: 500 of 500 right. Treat this as a check that the code works, not as accuracy: the test
  messages come from the same templates.
- **24 hand-written messages** in styles the templates do not have: **22 right**, all urgent flags right
  (4 urgent, 20 calm). The two misses were routed with high confidence: "Quên mật khẩu tài khoản app" went to
  payments (the word "tài khoản" means bank account in most training messages), and a shouted delivery
  complaint went to payments.
- Naive Bayes probabilities are overconfident (most are above 97%), so the 60% threshold seldom sends a
  message to a person. In use, let staff move a wrongly routed message and retrain on their corrections each
  week; that is where real accuracy comes from.

## Limits

- Trained on generated messages. Replace `generate` with your own labelled history (a few hundred per team).
- One team per message. "Hàng lỗi và bị trừ tiền 2 lần" needs two.
- For messages that need understanding rather than words, see reply drafts (solution 12).

Synthetic data only: all messages and order numbers are generated or written for this demo.
