# Escalation radar (AI solution 14)

Most angry customers calm down once someone answers. A few write to the director, post on Facebook or call a
lawyer, and by then it is too late to be kind. This demo ranks open support cases by the chance they escalate,
using signals any helpdesk already records, and says why each case is near the top.

## How it works

1. Nine signals per case: contacts in the last 7 days, days open, times reopened, angry words and shouting in
   the last message, a threat to go public or to a lawyer, order value, a missed promised callback, hours to
   first reply.
2. A logistic regression learns from past cases which signals came before an escalation. It is small enough to
   retrain every night.
3. Each open case gets a probability and the three signals that raised it most (weight × standardised value),
   for example "contacts in the last 7 days: 4; callback promised and missed".

## What the code guarantees (tests in `src/lib.rs`)

- On generated data the ranking is within 0.02 AUC of the rule that generated it, the best any model can do.
- A case with a threat and a missed callback names both as reasons and is at least twice the base rate.
- Flagging as many cases as the usual rule of thumb (a threat, or four contacts or more) catches at least as many
  real escalations.

## Run it

```sh
cargo run --release -p escalation-radar   # riskiest cases with reasons, AUC, comparison with the simple rule
cargo test -p escalation-radar
```

## Measured

On 24 December 2026, trained on 3,000 generated past cases and tested on 1,000 others (116 escalated, about 12%):

- AUC **0.737**, against 0.740 for the hidden rule that generated the data: the model has learnt nearly all there
  is to learn. The ceiling is low on purpose. Escalation depends on things no helpdesk records (a bad day, a
  friend who is a journalist), so the generator adds noise.
- At the same number of flagged cases (116), the radar's list held **36 escalations against 29** for the rule
  of thumb (31% against 25% precision).
- Seven of the eight riskiest cases did escalate.

With real history the numbers will differ; measure them the same way on cases from a month the model has not
seen.

## Limits

- It ranks; it does not decide. The use is "call these ten customers first today".
- The signals are counts and flags. Words matter too: combine with the urgent-word rules of solution 11.
- If agents learn that "days open" drives the score, they may close and reopen cases. Watch the reopen count.

Synthetic data only: every case is generated.
