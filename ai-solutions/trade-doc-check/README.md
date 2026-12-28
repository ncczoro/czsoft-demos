# Shipping document check (AI solution 69)

One shipment, three documents from three companies, each in its own layout and units. A weight that differs by a
swapped digit holds the container at the port; a consignee that does not match lets the bank refuse to pay.
Someone compares them line by line, usually in a hurry.

## How it works

1. The model copies the fields of one document at a time, each with the words it copied from.
2. Code brings pounds and kilograms, company names and number formats to one form.
3. Code compares: goods and quantities, line amounts and totals, packages, weights, parties, invoice number.
4. The container number is found and checked by its check digit, the delivery term against Incoterms 2020 and
   who pays the freight.

## What the code guarantees (tests in `src/lib.rs`)

- The model never says whether documents agree. It copies, code compares.
- A field without a real quote is listed for a person, and nothing is concluded from it.
- A document that agrees after converting units raises no alarm.

## Run it

```sh
cargo run --release -p trade-doc-check              # one shipment with two differences
cargo run --release -p trade-doc-check -- --only 3  # another of the nine
cargo run --release -p trade-doc-check -- --eval    # all nine, about five minutes on a laptop
cargo test -p trade-doc-check                       # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with `qwen3:4b-instruct` on Ollama: 9 invented shipments, 27 documents.

| What                      | Result     |
| ------------------------- | ---------- |
| Planted differences found | 10 of 10   |
| False alarms              | 0          |
| Fields left to a person   | 7 of 154   |
| Time for all              | 282 s      |

The instructions were adjusted on these same shipments: an earlier version raised one false alarm on a bill of lading
"to order of" a bank. Expect more fields left open with layouts it has not seen.

## Limits

- The papers here are text. Scans need a reading step in front, such as docling.
- It checks documents against each other, not against a letter of credit or a customs rule book.

Synthetic data only: every company, shipment and number is invented.
