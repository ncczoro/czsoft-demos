# Purchase order, receipt and invoice match (AI solution 2)

Before paying a supplier, accounts check three documents: what was ordered, what arrived, and what was billed.
Suppliers name products their own way ("Ghim kẹp tài liệu 32 ly" for "Kẹp giấy 32mm"), so the check is slow by
hand. This demo matches the lines and holds any invoice that does not agree, with the reasons.

## How it works

1. Lines with the same product code match directly.
2. Lines whose descriptions are clearly similar (character trigrams) match by text.
3. Only the lines still unclear go to a language model, with the open purchase order lines.
4. Code checks the model's answer: the PO line must exist, be still open, and be used once.
5. Code compares billed quantities with the goods receipt, prices with the order (1% tolerance), and the
   invoice total with its lines plus VAT. Only an invoice with no exception is "ready to pay".

## What the code guarantees (tests in `src/lib.rs`)

- A model answer that reuses a matched PO line, or points at a line that is not open, is ignored.
- Without a model, unclear lines stay unmatched and the invoice is held, never paid.
- Billing more than was received, a price change above 1%, a line not on the order, or a wrong total each
  hold the invoice.

## Run it

```sh
cargo run -p po-invoice-match                # three sample cases; uses a model for unclear lines
cargo run -p po-invoice-match -- --no-model  # code and text matching only
cargo test -p po-invoice-match
```

## Measured

On 24 December 2026 with qwen3:4b-instruct (Ollama), the model matched the two lines left to it correctly
and declined to match the delivery fee; code held the two problem invoices for the reasons above.

## Limits

- One invoice per purchase order; partial invoices across several receipts need a ledger of what is billed.
- The 1% price tolerance and VAT rate per invoice are simple settings, not tax advice.

Synthetic data only: suppliers are invented and marked "DỮ LIỆU MẪU".
