# Monthly KPI report with every number checked (AI solution 39)

A model writes a readable monthly report in seconds. Management will act on its numbers, so a wrong one, an
invented "difference", or "tăng" where sales fell is not acceptable. In this demo code computes every fact, the
model only writes the prose, and code reads each number back out of the text before anyone sees it.

## How it works

1. **Code computes the facts** from the month's data: revenue, change against last month, percentage of plan,
   revenue by region and channel with their changes and shares, orders, average order value, return rate (and its
   change in percentage points), new customers. Each fact is shown to the model the way it may be written:
   "4,82 tỷ đồng (4.823.500.000 đ)", "+12,5%", "+0,9 điểm phần trăm".
2. **The model writes** three short paragraphs in Vietnamese and is told not to calculate anything.
3. **Code reads every number back**: "4,8 tỷ", "12,5%", "10.647 đơn", "0,9 điểm phần trăm". Each must match a fact
   of the same kind, allowing exactly the rounding the writer used ("4,8 tỷ" may stand for 4,75 to 4,85 tỷ).
   Dates, years, month numbers and product sizes ("5L", "A4") are skipped.
4. **Code checks directions**: in each clause (sentences split at commas, "trong khi", "nhưng"), "tăng" or "giảm"
   must agree with the sign of the change its number describes.
5. **Code checks coverage**: revenue and its change must be stated.
6. A report with problems goes back once with them listed; if the rewrite still fails, it goes to a person with
   the problems marked.

## What the code guarantees (tests in `src/lib.rs`)

- Facts are computed from the data (channel shares add up to 100% within rounding).
- Vietnamese numbers are read with their units and rounding; dates, years and sizes are skipped.
- An honest report passes; every number in it changed by 10% is caught; a flipped "tăng"/"giảm" is caught; a
  calculated difference that is not a fact is caught; a report without revenue is caught.
- Two changes in one sentence are checked clause by clause ("Miền Nam tăng 21%, trong khi Miền Trung giảm 4,2%").
- A draft with a wrong number is rewritten once, and left to a person if still wrong.

## Run it

```sh
cargo run --release -p kpi-report-writer                # needs a model, see ../README.md#models
cargo run --release -p kpi-report-writer -- --seed 7    # other synthetic months
cargo test -p kpi-report-writer                         # no model needed
```

## Measured

On 24 December 2026 with `qwen3:4b-instruct` on Ollama, two sets of synthetic months (seeds 2026 and 7), three
reports each, about 30 s per set:

- **6 of 6** reports passed the check on the first draft: **125 numbers**, none wrong, no wrong direction. The
  rewrite step was never needed; it is covered by a test.
- **How sensitive the check is**, measured on those six reports: of 233 single numbers changed by ±10%, **225 were
  caught**. The 8 that got through landed exactly on another fact (Miền Bắc's 1,67 tỷ × 1,1 = 1,84 tỷ, which is
  Miền Nam's revenue). Of 60 single "tăng"/"giảm" flips, **57 were caught**; the rest were in clauses with both
  words, or by numbers that match changes of both signs.
- The model rounded the average order value to "0,4 triệu đồng" (386.498 đ). That passes, because it is correct to
  the digit written, but it is coarser than a reader would want; the facts list could ask for whole thousands.

## Limits

- The check proves each number is one of the facts, not that it sits next to the right label. A number swapped
  between two regions passes. To catch that, also match the label words in the clause (region, channel), or have
  the model mark which fact each number is.
- Rates and their changes: "tăng 0,9%" for a change of 0,9 percentage points is accepted, because it is common;
  a stricter check would require "điểm phần trăm".
- The commentary ("cần theo dõi…") is the model's judgement and is not checked. Keep it short and let the person
  sending the report own it.

Synthetic data only: the company, regions and figures are invented.
