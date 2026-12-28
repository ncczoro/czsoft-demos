# Model router (AI solution 84)

Teams either send everything to the best model and wonder about the bill, or everything to a cheap one and
wonder about the answers. Asking a model which model to ask costs a second and another call. And nobody checks
whether the router they installed does better than sending the same share of questions at random.

## How it works

1. You give it questions with a mark for each model: right or wrong.
2. It learns two things from the words and shape of a question: how likely the small model is right, and how
   likely the large one is.
3. The questions with the largest difference go to the large model, as many as the budget allows.
4. The report compares every budget with sending the same share by chance.

## What the code guarantees (tests in `src/lib.rs`)

- Learning and choosing happen on your computer, without a model and without a network.
- The same question always goes to the same model.
- The report never shows the router without the comparison by chance.

## Run it

```sh
cargo run --release -p model-router                                     # 2,000 invented questions and two examples
cargo run --release -p model-router -- "How do I reset my password?"    # which model gets your question
cargo run --release -p model-router -- --data answers.jsonl --price 20  # your own checked answers, one per line
cargo test -p model-router                                              # tests: no model, no network
```

## Measured

On 28 December 2026 with the answers published by [RouteLLM](https://github.com/lm-sys/RouteLLM): 14,042 questions
from 57 exam subjects (MMLU) and 1,319 word problems (GSM8K), marked for Mixtral 8x7B and GPT-4. One half served to
choose the three settings of the learner, the numbers come from the other half. The large model is taken as twenty times as
expensive. `prepare.py` makes both halves from the published files.

Subjects the router has seen (learned from 3,841 questions, tested on 3,840 others):

| To the large model | Right | By chance | Cost |
| ------------------ | ----- | --------- | ---- |
| none               | 67.4% | 67.4%     | 5%   |
| 20%                | 72.6% | 70.2%     | 24%  |
| 40%                | 75.3% | 73.1%     | 43%  |
| 60%                | 77.4% | 75.9%     | 62%  |
| all                | 81.5% | 81.5%     | 100% |

Subjects it has never seen (every second subject left out, 3,817 questions):

| To the large model | Right | By chance | Cost |
| ------------------ | ----- | --------- | ---- |
| none               | 70.1% | 70.1%     | 5%   |
| 20%                | 73.0% | 72.7%     | 24%  |
| 40%                | 75.9% | 75.3%     | 43%  |
| 60%                | 78.3% | 77.9%     | 62%  |
| all                | 83.0% | 83.0%     | 100% |

Half of the lead costs 33% of the questions on known subjects and 44% on new ones. By chance it costs 50%. Learning
takes a tenth of a second, choosing 20 millionths of a second.

## Limits

- It knows only what it has seen: on new subjects the gain over chance nearly vanishes.
- It needs some thousand questions whose answers somebody has checked.
- Exam questions are not your questions. Measure on your own before you trust a number.

The questions in the program are invented. The public answers are not part of this repository.
