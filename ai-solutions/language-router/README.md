# Language router (AI solution 97)

A shared inbox gets mail in twenty languages. A large model could sort it, for a price per message and a second
of waiting, and customer mail would leave the house for it. Simple tools always name one language, also for
three words that could be Danish as well as Norwegian, and the mail lands on the wrong desk.

## How it works

1. Greek, Arabic, Hebrew, Hindi, Thai, Japanese, Chinese and Korean are told by their letters.
2. For 27 languages it compares how often sequences of one to four letters occur.
3. It learned them from the Universal Declaration of Human Rights, five pages per language, and forty everyday
   words.
4. Every language that is close to the best one stays in the race. If they share a desk, the message goes there.

## What the code guarantees (tests in `src/lib.rs`)

- The message stays on your computer; no network is used.
- Numbers, links and addresses are ignored, and a message without words is not guessed at.
- Doubt is shown: the possible languages are named instead of one.

## Run it

```sh
cargo run --release -p language-router                                          # eight messages and six desks
cargo run --release -p language-router -- "Dobrý deň, kde je moja objednávka?"  # your own
cargo run --release -p language-router -- --check flores200/devtest             # folder of the public test sentences
cargo run --release -p language-router -- --learn texts/                        # make new profiles from en.txt, de.txt, …
cargo test -p language-router                                                   # tests: no model, no network
```

## Measured

On 28 December 2026 on the test part of
[FLORES-200](https://github.com/facebookresearch/flores): 1,012 sentences in each of 35 languages. The two settings of
the program were chosen on its development part.

| Text           | First guess right | whatlang | Sure  | Right when sure | Right language named |
| -------------- | ----------------- | -------- | ----- | --------------- | -------------------- |
| Whole sentence | 99.2%             | 98.3%    | 98.6% | 99.7%           | 99.6%                |
| First 8 words  | 96.8%             | 94.5%    | 93.0% | 99.1%           | 98.8%                |
| First 5 words  | 93.3%             | 88.8%    | 84.7% | 98.6%           | 97.6%                |
| First 3 words  | 85.8%             | 78.9%    | 69.8% | 97.8%           | 95.5%                |

whatlang 0.18 was limited to the same languages (`compare.rs`). When whatlang calls itself reliable it is right 99.9%
of the time, but for five words it does so for only half of them. Most mix-ups are between Danish and Norwegian,
Croatian and Slovene, Czech and Slovak. The sentences are not copied into this repository; the profiles are counts of
letter sequences.

## Limits

- Three words are often too few: 5 of 100 times the right language is not even among those named.
- It assumes one of its 35 languages. Dutch from South Africa or Serbian in Latin letters is taken for a
  neighbour.
- A message in two languages gets one answer.

The desks and messages are invented. The profiles were counted from public translations of the Universal
Declaration of Human Rights.
