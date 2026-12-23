# Translation that keeps the company glossary (AI solution 50)

A company that writes to customers in English wants the same words every time: "e-invoice", not "electronic
invoice" one day and "e-bill" the next. It also wants every amount, date and time to come through unchanged. Asked
simply to translate, a model picks its own words. This demo gives the model the glossary terms found in the text,
then **checks the translation in code**: every glossary term, number, date and time. Anything wrong is sent back
once with the problems listed, and anything still wrong goes to a person.

## How it works

1. **Glossary terms in the text.** The glossary (`data/glossary.tsv`) lists a Vietnamese term, the English term
   to use and translations to avoid. Matching ignores case and accent placement ("hoá đơn" is "hóa đơn"), and the
   longest term wins: "miễn phí vận chuyển" asks for "free shipping", not "shipping fee".
2. **The model translates**, with only those terms in its instructions.
3. **Code checks** the English:
   - each glossary term is used, as whole words, plural allowed. If it is missing, the problem names the
     alternative the model used ("not 'electronic invoice'");
   - dates, times and numbers match the source, read the same way in both languages: "15/01/2027" is
     "15 January 2027", "17h00" is "5 p.m.", "2 triệu" is "2 million" and "2,000,000", "1,5%" is "1.5%";
   - numbers are written the English way. "30.000 VND" in an English sentence reads as thirty;
   - the text is not left in Vietnamese.
4. **One retry** with the problems listed. If the second answer still fails, the translation goes to a person
   with its problems.

## What the code guarantees (tests in `src/lib.rs`)

- Glossary terms are found whatever the case or accent placement, whole words only ("không nợ" is not "công nợ"),
  and the longest overlapping term wins.
- Dates, times, amounts with scale words and percentages read the same in Vietnamese and English. "1.500 kg" is
  not read as thousands, and "12 months" is not a date.
- Each kind of problem is reported in words the model can act on. All 20 hand-written reference translations
  pass, and a mistake planted in any of them is caught.
- A flagged translation is retried once, with the problems in the request. A clean first answer is not retried,
  and a second failure goes to a person: never a third call.

## Run it

```sh
cargo run --release -p glossary-translate                    # needs a model, see ../README.md#models
cargo run --release -p glossary-translate -- --check-only    # the checker alone, no model needed
cargo test -p glossary-translate                             # no model needed
```

## Measured

On 24 December 2026, with qwen3:4b-instruct running locally at temperature 0. Two runs gave identical
translations. There are 20 short business texts (support replies, contract clauses, warehouse and HR notes) with
38 glossary terms and 48 numbers, dates and times.

|                                    | Plain request | Glossary in the prompt | Glossary, check, one retry |
| ---------------------------------- | ------------: | ---------------------: | -------------------------: |
| Texts passing every check          |      3 of 20  |               18 of 20 |                   19 of 20 |
| Glossary terms used                |     13 of 38  |               38 of 38 |                   38 of 38 |
| Numbers, dates and times kept      |     46 of 48  |               47 of 48 |                   47 of 48 |
| Numbers written the Vietnamese way |            0  |                      2 |                          0 |

- **The glossary is what changes**. Asked simply to translate, the model used its own words for 25 of the 38
  terms: "electronic invoice" (4 times), "discount" for "trade discount" (3), "working hours" (2),
  "acceptance protocol", "framework contract", "loyal customer", "tax code", "delivery fee". With the terms in the
  prompt it used all 38.
- **No number was lost in any run**, and none was added. The "missing" ones were written as words: "seven
  working days", and "quý 1" as "the first quarter". The checker reads digits only, so it flags them.
- **Retries**: 2 of the 20. "Shipping fee is 30.000 VND" came back as "30,000 VND" and passed. "The first
  quarter" came back unchanged and went to a person, though it is right: that is the one false alarm.
- **The checker itself**: the 20 hand-written translations raise no alarm, and 73 planted mistakes were all
  caught: a digit changed (20), a glossary term swapped for a common alternative in every place it appears (20),
  a date written month first (7), a number written the Vietnamese way (6), the text left in Vietnamese (20). The
  references were written alongside the checker, so the 0 shows it reads the forms used there, not every form a
  translator might use.
- **Added after the first run**: the rule for numbers written the Vietnamese way. Reading the first run's
  translations, "30.000 VND" had passed every check. The same reading found three errors that no rule here can
  catch:
  - "cà phê nhân" (green coffee) became "roasted coffee" in every run;
  - "Công ty TNHH Mẫu Ba" became "company name TNHH Mau Ba";
  - "đổi" (exchange) became "return".
- **Time**: 1.2 s per text for the plain request, 1.5 s with the glossary, the check and the retries.
- Not measured with Claude: no API key was available on the day.

## Limits

- **The meaning is not checked**, only the glossary, the numbers and the format. The coffee example above passed
  every check. For contracts and anything legal, a person reads the translation before it is sent.
- A glossary term used once passes, even if another place where it should appear is translated differently.
- Numbers written as words ("seven", "first") and durations like "24h" are read differently from their digits
  and raise false alarms; names that lose their accents ("Mẫu" → "Mau") are not noticed.
- The glossary is plain matching. A term that changes with grammar in English ("purchase-order number") or a
  Vietnamese term with two meanings needs a person to write the entry with care.

Synthetic data only: the texts, companies, codes and phone numbers are invented.
