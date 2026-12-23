# Marking what the sources do not support (AI solution 45)

A chatbot that answers from your documents can still say 14 days when the policy says 7, drop the "if the box is
unopened", or promise a branch you do not have. Checking that a quote exists ([cited-answers](../cited-answers/))
proves the passage is real, not that every sentence of the answer agrees with it. This demo checks **each
sentence** of an answer against the sources and marks the ones they do not support. **No model is involved**:
it runs in a fraction of a millisecond per sentence, so it can sit after every answer.

## How it works

The sources are the store policy from cited-answers, split into passages at its headings. For each sentence of an
answer, in this order:

1. **Numbers**: every number (with its scale: `500k`, `1,5 triệu`, `10%`) must appear in a source sentence about
   the same thing as the clause around it, or in the customer's question. A number found only elsewhere in the
   policy is reported as such: "12 is in the sources (§2.1), but not for this".
2. **Names**: capitalised names ("Đà Nẵng") must appear somewhere in the sources.
3. **Words**: at least half of the sentence's words and word pairs must be found in one passage. Stop words,
   ways of addressing the customer and lead-ins ("Theo chính sách,") do not count; spellings ("hoá"/"hóa") and a
   short list of same-meaning wordings ("không mất phí" = "miễn phí", "quý khách" = "khách hàng") are unified.
4. **Opposite**: the sentence must not differ from its closest source sentence by a negation ("không", "chưa").
5. **Conditions**: conditions in that source sentence ("nếu…", "cho đơn từ…", "trong vòng…", "kỳ hạn…") must
   still be there.

Sentences with nothing to check ("Cảm ơn bạn!") are passed through.

## What the code guarantees (tests in `src/lib.rs`)

- "500.000" and "TP. Hồ Chí Minh" do not split sentences; "1,5 triệu", "500k" and "10%" are read with their scale.
- A reworded policy sentence passes; a changed number, a number moved to another product in the same passage, a
  place not in the policy, an added "không", a dropped condition and an invented promise are each caught, by the
  check meant for them.
- A sentence combining two facts keeps the right number for each.
- Known same-meaning wordings pass, and numbers taken from the customer's question are accepted.

## Run it

```sh
cargo run --release -p grounding-check    # no model needed
cargo test -p grounding-check
```

## Measured

On 24 December 2026:

- **The sample answer** (six sentences to "I bought a TV 10 days ago, can I return it?"): the three wrong ones are
  marked, each for the right reason (14 days, Đà Nẵng, a 200.000 đ voucher), the two right ones pass, and the
  thank-you is skipped.
- **341 generated sentences** (three seeds), made from the policy's own sentences:

  | Sentence | Count | Checker flagged | Half-the-words rule flagged |
  | --- | --- | --- | --- |
  | Faithful, reworded | 161 | **0** | 0 |
  | Number changed | 42 | **42** | 0 |
  | "không" added or removed | 42 | **42** | 0 |
  | Condition left out | 18 | **18** | 0 |
  | Product, place or method swapped | 30 | **6** | 0 |
  | Promise not in the policy | 48 | **45** | 6 |

  The rule many teams start with (supported if half its words appear in the sources) misses almost everything:
  a wrong answer reuses the policy's words. 341 sentences take about 80 ms.
- **Read these numbers with care.** The faithful sentences are close copies with prefixes and synonyms (38 of
  them use words the checker's synonym list does not know; none were flagged), the dropped conditions are cut at
  the same cue words the condition check looks for, and the swaps and added promises were written by the same
  person who wrote the checks. On **ten hand-written hard cases** it was right on **5**:
  - right: a wrong screen size (43 inch), a condition dropped with other words ("cho mọi đơn hàng"), a
    contradicted repair rule, and two faithful paraphrases;
  - wrong: numbers in words ("một tuần" for 7 days), clock times ("9 giờ tối" for 21 giờ), units ("2 năm" for 24
    months), arithmetic (a 40% discount is under the 50% limit, but the sentence matched the "không áp dụng"
    rule), and a reversal without a negation word ("trừ ngày lễ" for "kể cả ngày lễ").
- **Swaps in lower case get through** (24 of 30): "laptop" for "điện thoại", "ví điện tử" for "thẻ tín dụng",
  "tiền mặt" for "chuyển khoản". The sentence keeps most of the policy's words and all of its numbers.
- The word threshold is 0.5, set before measuring. At 0.6 all 48 invented promises were caught with no faithful
  sentence flagged, but the faithful sentences here are near-copies; the one real paraphrase among the hard cases
  scores 64%, so we kept the lower bar.
- The first version matched numbers per passage. It missed 2 of 42 changed numbers (a phone given the TVs' 24
  months, an accessory given 12) and wrongly flagged a correct "24 tháng" in a sentence that combined two
  passages; numbers are now matched per clause against single sentences.

## Limits

- This is a cheap first line: it catches the errors that matter most (numbers, negations, conditions, invented
  names) and cannot judge meaning. For swaps, arithmetic and paraphrases, add a second pass: an entailment model,
  or Claude asked whether each flagged or unflagged sentence follows from its passage.
- Read numbers written in words, clock times and units (months ↔ years) before comparing; the vn-amounts demo
  reads Vietnamese amounts in words.
- Grow the synonym list from real answers, and keep the hard cases as the regression test.

Synthetic data only: the shop, its policy and the answers are invented.
