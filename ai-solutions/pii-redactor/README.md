# Masking Vietnamese personal data before it reaches a model (AI solution 42)

Support tickets, emails and chat logs are full of phone numbers, citizen ID numbers, bank accounts, addresses and
names. Vietnam's personal data rules (Nghị định 13/2023/NĐ-CP, and the Law on Personal Data Protection that
follows it) make sending them to an outside service a decision to justify, not a default. This demo replaces each
piece of personal data with a token before the text leaves, and puts the values back when the answer returns.
**No model is involved.**

## How it works

1. **Recognisers** find emails, mobile numbers (`0912 000 345`, `+84 912…`, `0912.000.345`), 12-digit citizen
   IDs, bank accounts after "STK" or "số tài khoản", tax codes after "MST", licence plates (`30A-123.45`), birth
   dates after "sinh ngày", addresses after "Địa chỉ" or "giao tới", and names after a cue: "Họ tên:",
   "Người nhận:", "mình là", "tên là", or anh / chị / ông / bà / cô / chú / bác followed by capitalised words.
2. **Checks cut false alarms**: a 12-digit number is a citizen ID only if it starts with one of the 63 province
   codes and its fourth digit is a valid century-and-sex digit (0–3), so order numbers like `202612270924` stay.
   Numbers glued to letters (`SP0912345678`, `DH58162169`) are never phone numbers.
3. **Reversible tokens**: each value becomes `[PHONE_1]`, `[NAME_1]`…, the same value always gets the same token
   (spaces and dots in numbers ignored), and the table stays on your side.
4. **Restore with a check**: tokens in the model's answer are swapped back. A token not in the table (`[PHONE_2]`
   when there was one phone) or mangled (`PHONE 1`) is listed for a person instead of passed on.

## What the code guarantees (tests in `src/lib.rs`)

- Citizen IDs need a real province code and a century digit 0–3.
- The same phone written two ways gets one token; restoring gives back the original text.
- Invented and mangled tokens are flagged.
- Order numbers, amounts, hotlines, product codes and dates stay untouched.
- On 120 generated messages every planted value is hidden and every look-alike kept.

## Run it

```sh
cargo run --release -p pii-redactor                       # no model needed
cargo run --release -p pii-redactor -- --messages 5000
cargo test -p pii-redactor
```

## Measured

On 24 December 2026:

- **600 generated support messages** (six message types, 1,700 planted values, 1,100 look-alikes) in 14 ms: every
  planted value hidden, every look-alike kept. The rule many teams start with (hide emails and runs of nine or
  more digits) hid the emails and numbers too, but no names, addresses, plates or birth dates, and destroyed 300
  look-alikes (12-digit order numbers, product codes).
- **These messages come from the same patterns the recognisers were written for**, so the 100% says the code does
  what it intends, not how it will do on your tickets. On **eight hand-written hard cases** it hid **5 of 11**
  values and wrongly hid one place name:
  - missed: names without a cue ("Lan ơi, đơn của Hùng…"), a citizen ID typed with spaces, an email spelled
    "at … dot", a phone number in words, an address after "ở" (not one of the cue words);
  - wrongly hid: "Bà Rịa" (the province) as the name "Rịa" after "bà".

## Limits

- Names without a cue word are the hard part. A Vietnamese named-entity model (for example one trained on
  [VLSP](https://vlsp.org.vn/) data) finds more, at the cost of a model to run; keep the pattern recognisers as a
  floor either way.
- Add the formats your own data uses (spaced IDs, internal customer numbers), and run the hard-case list with each
  change; it is the regression test that matters.
- Masking reduces what leaves; it does not make sending lawful by itself. Record why the processing is needed and
  keep the token table as protected as the original data.

Synthetic data only: every name, number and address is generated; the ID numbers follow the official layout
with zeros in the middle digits.
