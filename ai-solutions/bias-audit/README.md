# Bias audit (AI solution 93)

A filter for applicants, loans or fraud says yes more often to some groups than to others. Rules in the United
States use four fifths of the best rate as the line, and many dashboards print just that ratio. With thirty
people in a group, the ratio falls below the line by chance alone; with a thousand, a real gap can hide in one
corner, such as women over fifty.

## How it works

1. For every group: people, share chosen, and that share compared with the best group.
2. Fisher's exact test says how often chance alone makes such a gap; the bar rises with the number of groups.
3. Before it calls a group fine, it checks whether a serious gap would show at all with so few people.
4. If you know who deserved a yes, it also compares missed and wrong decisions per group.

## What the code guarantees (tests in `src/lib.rs`)

- "Too few people to tell" is an answer of its own, never shown as "fine".
- Two traits can be crossed, so a gap in one corner is not averaged away.
- Names and personal details are not needed: group, decision, and the truth if known.

## Run it

```sh
cargo run --release -p bias-audit                                            # four groups of invented applicants
cargo run --release -p bias-audit -- decisions.csv                           # your own: group,chosen,deserved
cargo run --release -p bias-audit -- --eval                                  # 8,000 invented employers
cargo run --release -p bias-audit -- --json | python3 bias-audit/compare.py  # 300 tables worked out by fairlearn and SciPy as well
cargo test -p bias-audit                                                     # tests: no model, no network
```

## Measured

On 28 December 2026, 1,000 invented employers per line with four groups each. "Unfair" means that the last group is
chosen at 0.6 of the rate of the others.

| Employers | Smallest group | Four-fifths rule alone | This audit | Says "too few" |
| --------- | -------------- | ---------------------- | ---------- | -------------- |
| fair      | 30             | 84.5%                  | 1.2%       | 77.8%          |
| fair      | 100            | 54.5%                  | 2.0%       | 4.3%           |
| fair      | 300            | 15.3%                  | 2.3%       | 0%             |
| fair      | 1,000          | 0.3%                   | 0.1%       | 0%             |
| unfair    | 30             | 90.9%                  | 11.8%      | 75.0%          |
| unfair    | 100            | 96.4%                  | 53.8%      | 4.2%           |
| unfair    | 300            | 99.9%                  | 95.7%      | 0%             |
| unfair    | 1,000          | 100%                   | 100%       | 0%             |

The rule alone finds more of the unfair ones because it accuses nearly everybody. Rates, ratios, hits and false hits
of 1,058 groups were compared with fairlearn 0.16 (no difference), the probabilities with SciPy 1.18 (largest
difference 0.00000000002).

## Limits

- A gap is a question, not proof of discrimination; and no gap is no proof of fairness.
- With 100 people in the smallest group it finds only half of the gaps of 0.6.
- Laws differ. The four-fifths rule is a rule of thumb from the United States.

Synthetic data only: every company, person and number here is invented.
