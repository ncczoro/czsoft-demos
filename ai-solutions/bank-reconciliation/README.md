# Bank reconciliation (AI solution 3)

Every morning someone matches incoming transfers to open invoices. Memos are messy ("TT HOA DON SO 45",
"CK TIEN HANG"), customers pay two invoices at once, banks deduct fees, and owners pay from personal accounts.
This demo matches what it can be sure of and sends the rest to a person. No AI model: scored rules are cheaper,
explainable and measurable.

## How it works

Each transfer is scored against each open invoice:

| Evidence | Points |
| --- | --- |
| Same amount | 3 |
| Amount less a bank fee (up to 22,000 đ) | 1.5 |
| Invoice number in the memo (`HD0123`, `HOA DON SO 123`) | 3 |
| Customer's name in the payer or memo (share of name words found) | up to 1.5 |
| Paid before the invoice date | −2 |

A transfer is matched when the best invoice scores at least 4, beats the next by at least 1, and the amount
fits (in full, or less a fee). A memo naming several invoices whose amounts add up pays all of them. Everything
else goes to a person with the top candidates.

## What the code guarantees (tests in `src/lib.rs`)

- A partial payment is never matched automatically.
- Two invoices with the same amount and no other clue go to a person.
- A mistyped invoice number loses to the right amount and name.
- Interest and other credits are not matched to invoices.

## Run it

```sh
cargo run -p bank-reconciliation            # one generated month, first 25 transfers
cargo run -p bank-reconciliation -- --eval  # 20 generated months
cargo test -p bank-reconciliation
```

## Measured

`--eval` over 20 generated months (990 payments), 24 December 2026: **844 of 844** automatic matches were
right, **85.3%** of payments were matched automatically, and 146 went to a person (personal payers with no
memo, partial payments). The data comes from the demo's own generator, whose memo styles we wrote; real
statements have more variety, so expect lower automatic coverage at first.

## Limits

- One currency (VND) and one bank format; a real system reads each bank's statement export.
- Overpayments and credit notes are not handled.

Synthetic data only: companies are invented ("Mẫu") and personal names are generic.
