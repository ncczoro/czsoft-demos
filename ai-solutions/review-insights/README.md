# What reviews say, by aspect (AI solution 13)

Star ratings say how happy customers are, not why. Two products with 4 stars can have opposite problems: one
ships slowly, the other breaks. This demo reads review text and counts praise and complaints per aspect
(delivery, packaging, quality, price, service), with the clause behind every count. No language model.

## How it works

1. **Clauses.** Reviews are split at sentence ends, commas and contrast words ("nhưng", "tuy nhiên", "còn"), so
   "Hàng tốt nhưng giao chậm" becomes "Hàng tốt" and "giao chậm".
2. **Aspect.** Keywords per aspect; longer keywords claim their words first, so "hàng" in "giao hàng" counts for
   delivery, not quality. A clause with feeling but no aspect ("rất hài lòng") belongs to the aspect before it.
3. **Sentiment.** A small Vietnamese lexicon of positive and negative words and phrases. A negator in the three
   words before flips and softens ("không tệ" is good, less than "tốt"); "rất", "quá" strengthen.
4. **Typed without accents.** The lexicon matches without accents too, except words that become other common
   words: "goi" (gói, gọi), "loi" (lỗi, lời), "hoi" (hời, hỏi), "em" (êm, em). Those are skipped rather than
   misread.

## What the code guarantees (tests in `src/lib.rs`)

- "Hàng tốt nhưng giao chậm quá" is praise for quality and a complaint about delivery.
- "không tệ" is positive but weaker than "tốt"; "không hài lòng" is negative, with or without accents.
- At least 85% of aspect opinions in generated reviews and 75% in the hand-written ones are read right.

## Run it

```sh
cargo run -p review-insights                  # summary table for 1,000 generated reviews, and both test sets
cargo run -p review-insights -- --verbose     # each hand-written review: expected and found
cargo run -p review-insights -- "Giao nhanh nhưng hộp móp, máy chạy êm"
cargo test -p review-insights
```

## Measured

On 24 December 2026:

- 1,000 generated reviews (30% without accents), a different seed from the examples: **1,570 of 1,785** aspect
  opinions read right (88%), 35 opinions found that were not there. Most misses are reviews typed without
  accents where the only clue was a skipped word ("may chay em", "hop bi mop").
- 16 hand-written reviews: **27 of 27** opinions read right, one extra (a product "không sao" after a dented box
  counted as quality praise). We fixed three rules after reading these reviews, so they are not a held-out
  test; expect lower on real reviews.

## Limits

- Sarcasm ("giao nhanh ghê, có 10 ngày") reads as praise.
- The lexicon is small. Add your shop's words (product names, "đường may", "size") before relying on it.
- When you need nuance rather than counts, send the clauses this demo flags as negative to a language model; it
  costs far less than sending every review.

Synthetic data only: all reviews are generated or written for this demo.
