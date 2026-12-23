# Supplier form from free text (AI solution 5)

New suppliers send their details in an e-mail or a chat message, in any order and style. Someone types them
into the supplier form, and a wrong tax code or account number costs money later. This demo fills the form,
and every value on it can be traced to the words it came from.

## How it works

1. A language model fills eight fields (company, tax code, address, representative, phone, e-mail, account
   number, bank) and, for each, copies the passage it took the value from.
2. Code accepts a value only if the passage is in the document word for word, the value is inside the passage,
   and the value has the right shape: a 10-digit tax code (or 10-3 for a branch), a Vietnamese phone number,
   an e-mail address, an account number of 6 to 20 digits.
3. Missing fields become questions for the supplier; rejected ones go to a person with the reason.

## What the code guarantees (tests in `src/lib.rs`)

- A value whose quote is not in the document, or that is not inside its quote, is rejected.
- A nine-digit tax code is never accepted.
- Phone numbers, account numbers and tax codes are normalised (spaces and dots removed).
- Nothing is filled from the model's memory: an empty answer means "ask the supplier".

## Run it

```sh
cargo run -p form-extractor              # first sample document; needs a model, see ../README.md#models
cargo run -p form-extractor -- --eval    # all three documents
cargo test -p form-extractor
```

## Measured

With qwen3:4b-instruct (Ollama) on 24 December 2026, **23 of 24** fields matched the expected form across the
three sample documents, including the nine-digit tax code correctly sent to a person. The miss: the model
copied an account number with a digit dropped into its quote for the bank name, so code rejected the bank name
and asked a person. After the first run we added two normalisations (brackets after a company name, a full stop
after an e-mail), so these documents are not a held-out test.

## Limits

- Text only. Scanned certificates need OCR first (for example ocrs or a vision model).
- Shape checks are not registry checks: a well-formed tax code can still belong to someone else.

Synthetic data only: companies, people, tax codes (`000000001x`) and accounts are invented.
