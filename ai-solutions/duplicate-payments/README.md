# Duplicate supplier invoices (AI solution 30)

Accounting systems refuse an invoice number that the same supplier record already has. The duplicates that get
through, and get paid twice, look different: the supplier exists twice in the master data, the number was typed
without its series or with a letter O for a zero, two digits were swapped, or the amount was keyed with VAT the
second time. This demo finds them before payment. No language model.

## How it works

1. **One company, several records.** Supplier records are grouped when they share a tax code or the same name once
   legal words are removed ("Công ty TNHH Mẫu Phát" = "CTY MAU PHAT").
2. **Invoice numbers compared as people mistype them**: series, spaces and leading zeros ignored, O read as 0 and
   I or L as 1. Two numbers are the same, differ by a typo (neighbouring digits swapped, a digit missing or
   extra), differ in one digit, or are different.
3. **Amounts** match when equal or when one is the other plus 8% or 10% VAT.
4. **Decision**:
   - same number in one company: flag (unless it is the same text on the same record, which the system refuses);
   - a typo apart, same amount, within 45 days: flag;
   - one digit apart, same amount, within 7 days: flag. Without the 7-day window, every monthly invoice (rent,
     service fees: same amount, consecutive numbers) would be flagged.

Each flag gives its reason, e.g. "same invoice number (1C26TEA-00004695 / 1C26TEA-O0004695); supplier entered twice
in the master data".

## What the code guarantees (tests in `src/lib.rs`)

- Numbers with and without series, zeros and O/0 match; swapped digits are a typo; consecutive numbers are one
  digit apart.
- Supplier records with the same tax code, or the same name without legal words, are one company.
- Twelve monthly invoices with the same amount are not flagged.
- On a generated year, at least 38 of 40 planted duplicates are found with at most 3 other pairs, and the system's
  own check finds none of them.

## Run it

```sh
cargo run --release -p duplicate-payments              # seed 2026
cargo run --release -p duplicate-payments -- --seed 1
cargo test -p duplicate-payments
```

## Measured

On 24 December 2026, four generated years (seeds 2026, 1, 2, 3): 40 supplier companies, 10 of them entered twice
(half of the second records without tax code), 4,500–4,700 invoices, a monthly fixed fee for every fifth supplier,
and 40 planted duplicates per year (series left out, swapped digits, lower case and spaces, O for 0, second
supplier record, 25% keyed with 8% VAT).

| Seed | Planted found | Other pairs flagged | At stake      | System's own check | Monthly pairs without the 7-day window |
| ---- | ------------- | ------------------- | ------------- | ------------------ | -------------------------------------- |
| 2026 | 40 of 40      | 0                   | 9.59 billion đ | 0                  | 256                                    |
| 1    | 40 of 40      | 0                   | 8.58 billion đ | 0                  | 328                                    |
| 2    | 40 of 40      | 0                   | 7.98 billion đ | 0                  | 264                                    |
| 3    | 40 of 40      | 0                   | 7.58 billion đ | 0                  | 384                                    |

The planted duplicates follow the patterns the rules were written for, so finding all of them is expected; the
numbers that matter are the honest invoices left alone (no other pairs) and the 256–384 monthly invoices a
simpler rule would flag. A first version of the generator let a swapped-digit typo produce a number that the
supplier already had; the system would refuse that at entry, so the generator now does too.

## Limits

- A duplicate with a different amount and a different number (a credit note netted wrongly, a partial re-bill)
  needs a person reading the documents.
- Checking each invoice against the tax authority's e-invoice records stops fake and cancelled invoices too; that
  needs a real connection.
- Fix the master data: merge supplier records that the grouping finds.

Synthetic data only: suppliers, tax codes, invoices and amounts are generated.
