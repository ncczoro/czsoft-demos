# Vietnamese amounts: chat shorthand and invoice words (AI solution 48)

In chat, prices are written the way people say them: "2tr5", "500k", "1 tỷ 2", "2 củ", "hai triệu rưỡi". On
an invoice, the total must also be written in words ("Mười hai triệu sáu trăm năm mươi nghìn đồng"), and words
that disagree with the digits mean cancelling and reissuing the invoice. Both are rules, so this demo is code:
**no model**.

## How it works

1. **Writing in words** follows the usual invoice reading: groups of three digits with nghìn, triệu, tỷ (and
   nghìn tỷ); "mốt" and "lăm" after the tens ("hai mươi mốt", "hai mươi lăm"); "linh" for a zero ten
   ("một trăm linh năm"); and inner groups read in full ("một triệu không trăm năm mươi đồng").
2. **Reading** splits at the largest scale word and reads each side: "2tr5" and "1 tỷ 250" are the leading digits
   of the next unit down (2.5 million; 1.25 billion), "rưỡi" is half the unit, and slang works: "củ" (a million), "lít"
   (a hundred thousand), "tỏi" (a billion). Accents are optional: "2 trieu ruoi" reads the same.
3. **Finding amounts in chat**: a run counts as money only with a scale word (k, nghìn, triệu, tỷ…), a currency
   word (đ, đồng, VNĐ) or thousands separators, so "30%", "2 cái", "tháng 13" and "15/12" are left alone. A run
   written in digits takes no number words, so "500k một cái" is 500,000 and not 500,100.
4. **Checking an invoice**: the "Bằng chữ" words are read back and compared with the digits. Words that are not
   part of a number are reported, not guessed.

## What the code guarantees (tests in `src/lib.rs`)

- Twelve amounts, from 0 to 2,000,500,000,000 đ, are written exactly as an accountant would write them.
- 20,000 random amounts written in words read back to the same number; "lẻ" for "linh", "tư" for "bốn",
  "ngàn" for "nghìn" and a trailing "chẵn./." are accepted.
- Shorthand, slang, unaccented text and amounts next to percentages and dates are read right.
- Words that disagree with the digits are caught, with what each says.

## Run it

```sh
cargo run --release -p vn-amounts    # no model needed
cargo test -p vn-amounts
```

## Measured

On 24 December 2026:

- **Round trip**: every amount from 0 to 1,000,000, plus a million random amounts of up to 15 digits, written in
  words and read back: **0 wrong** of 2,000,001, in 12.5 s.
- **Chat**: **33 of 33** hand-written messages read right, and **15 of 15** written after the parser and run once.
  The same person wrote the parser and both sets, so read this as the rules working as intended, not as a
  measure on your customers' messages.
- **Invoices**: 2,000 generated totals (line items plus 8% or 10% VAT), 342 with a planted mistake: a wrong digit
  word, a group left out, nghìn and triệu swapped, or two digits of the amount swapped. **All 342 flagged, none of
  the 1,658 correct ones.** For example, 58,512,300 written as "Năm mươi tám nghìn năm trăm mười hai triệu ba
  trăm đồng" is reported as "the words say 58.512.000.300". Mistakes that do not change the value ("lẻ" for
  "linh") are not mistakes and were not planted.
- The first round trip also tried amounts of 16 to 18 digits, and 97,967 of them failed: reading uses 64-bit
  floating point, which holds whole numbers exactly only below about 9 × 10^15. The supported range is now stated
  (up to 999 nghìn tỷ đồng); a reading in integer arithmetic would lift it.

## Limits

- Ambiguous shorthand is read one way. In chat, "1 tỷ 2 trăm" is read as 1.2 billion (the "2" is taken as shorthand
  and "trăm" is dropped); on an invoice line, "một tỷ hai trăm" is read strictly as 1,000,000,200. A range like
  "8-10 triệu" gives only 10,000,000. Show the amount back to the customer before acting on it.
- Plain numbers without a unit ("giá 500") are not read as money: in chat, "500" often means 500,000.
- Other currencies and units (USD, "đô") are not handled.

Synthetic data only: the messages and invoices are invented.
