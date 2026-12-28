# Product label check (AI solution 53)

Missing or wrong allergen labels are among the most common reasons for food recalls. Usually the recipe is right
and the roll of labels is not, or the date printer still has yesterday's lot. Somebody signs a sheet at the
start of the shift, at six in the morning, after comparing thirteen digits by eye.

## How it works

1. A vision model copies the fields from the picture. It is not told what should stand there.
2. Code compares each field with the order: date in the format of the country, set of allergens, weight with
   unit, lot.
3. A field that differs is read a second time, alone and enlarged. Twice the same: stop. Two different readings:
   somebody looks.
4. The bar code is read from the stripes by code, with its check digit. No model takes part.

## What the code guarantees (tests in `src/lib.rs`)

- The model never sees the expected values, so it cannot repeat them to please.
- A missing allergen is a mistake even if everything else is right; traces are not mixed up with ingredients.
- What cannot be read calls a person. It never counts as right.

## Run it

```sh
cargo run --release -p label-check                                                     # four labels, two of them wrong
cargo run --release -p label-check -- --draw .                                         # writes six sample labels as pictures
cargo run --release -p label-check -- --eval                                           # 24 labels, half of them with one mistake
cargo run --release -p label-check -- --stripes 1000 | python3 label-check/compare.py  # 1,000 bar codes against python-barcode; no model
cargo test -p label-check                                                              # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with qwen3-vl:4b-instruct on a laptop. 24 drawn labels of eight products, half of them with one
mistake: a wrong lot, date, weight, bar code or a missing allergen.

|                                           | Labels | Line stopped | Somebody looks | Let through |
| ----------------------------------------- | ------ | ------------ | -------------- | ----------- |
| **one mistake, this program**             | 12     | 12           | 0              | 0           |
| **no mistake, this program**              | 12     | 0            | 0              | 12          |
| one mistake, model asked "does it match?" | 12     | 11           | 0              | 1           |
| no mistake, model asked "does it match?"  | 12     | 0            | 0              | 12          |

The simple question does better than expected on clean pictures. What it cannot do is say what it has read, and it let
one wrong label through. On one label the two readings of the lot differed, "C8398T" and "C6399T": that is the case in
which somebody has to look.

The bar code reader was checked against [python-barcode](https://github.com/WhyNotHugo/python-barcode): 1,000 random
numbers give the same stripes, and all of them are read back.

## Limits

- The labels are drawn, straight and flat, with a noisy background and missing dots. Real ones shine, fold and
  curve around bottles.
- The bar code reader expects a clean picture. On a real line a hand scanner does that job.
- O and 0, I and 1 look alike in the printer's font and count as the same.

Synthetic data only: every company, person and number here is invented.
