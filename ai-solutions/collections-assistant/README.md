# Payment reminder drafts (AI solution 31)

Chasing overdue invoices takes an accountant's afternoon each week, and a reminder with a wrong amount, a wrong
account number or a threatening sentence does more harm than no reminder. This demo lets a model write the
Vietnamese message and lets code check every fact in it before a person approves and sends it.

## How it works

1. **Code decides** from the ledger: the stage (friendly up to 15 days overdue, firm to 45, final notice after),
   the total owed, and the pay-by date (7 days for firm, 5 for final). The model never adds or picks dates.
2. **The model writes** the message from those facts, with the stage's tone. The final notice may state one
   consequence, word for word: "tạm dừng giao các đơn hàng mới".
3. **Code checks the draft** (`check` in `src/lib.rs`):
   - every overdue invoice named, and no invoice the ledger does not have;
   - every amount is an invoice amount or the total; the total is there when there are several invoices;
   - every date is a due date, the pay-by date or the customer's broken promise date;
   - the company's bank account exactly right, and no other account-like number;
   - the right form of address ("chị Lan", never "anh Lan");
   - no threats (lawsuits, courts, police, bad-debt records, penalties…), no consequence before the final stage;
   - under 180 words.
4. A failed draft goes back to the model once with its problems listed; if it fails again, a person writes it.
   Every draft that passes still goes to a person to approve: code checks facts, not tone.

## What the code guarantees (tests in `src/lib.rs`)

- Stages and totals follow the ledger.
- A correct final notice passes; a wrong amount, account digit, form of address, invoice number or date, a
  threat, or a changed consequence is each caught.
- A failed draft is sent back with its problems, and the rewrite is checked again.

## Run it

```sh
cargo run -p collections-assistant -- --plan           # stages, totals, pay-by dates; no model
cargo run --release -p collections-assistant           # needs a model, see ../README.md#models
cargo test -p collections-assistant
```

## Measured

On 24 December 2026 with `qwen3:4b-instruct` on Ollama, six customers (two friendly, two firm, two final notices;
one to three invoices each), 1 min 7 s:

- **4 of 6** drafts passed every check on the first try, **1** after one rewrite (a final notice), and **1** was
  left to a person: both drafts of the 96.8 million đ final notice left out the bank account.
- No draft had a wrong amount, date, invoice number or form of address, and none threatened.

What the checks do not catch, and the person approving should: the model opened every message with "Anh Minh
ơi", which is casual for a company, and one firm reminder spoke of the customer in the third person ("khách đã
hẹn thanh toán…") inside a message to that customer.

Claude was not measured (no API key was available on the test machine).

## Limits

- Pronouns and tone depend on the relationship; keep a per-customer form of address and greeting in the ledger.
- The stages, deadlines and the allowed consequence are examples. Late-payment interest or legal steps belong to
  the contract and to a person, never to a generated message.
- Send reminders from the accounting system with the invoice attached, so the customer can check.

Synthetic data only: customers, contacts, invoices and the bank account are invented.
