# Spreadsheet clean-up with a fixed list of actions (AI solution 40)

Customer lists arrive typed by many hands: "NGUYỄN văn an", "+84 912 345 678", "12,5tr", "Sài Gòn", "05-03-90".
Asking a model to "clean this file" and trusting what comes back means trusting every cell to a guess. In this
demo the model only chooses one action per column from a fixed list; code tests, applies and reports.

## How it works

1. **The model sees the headers and six sample values per column** and chooses one action for each from a fixed
   list: `person_name`, `phone_vn`, `email`, `date_day_first`, `date_year_first`, `province_vn`, `amount_vnd`,
   `trim_text` or `leave_as_is`. The schema is built from the headers, so every column gets exactly one choice
   and nothing outside the list is accepted. It cannot write code or edit cells.
2. **Code tests each choice on the whole column** and refuses an action that cannot read more than 30% of its
   values (a date action on an amount column), leaving that column as it was.
3. **Code applies the actions**: Vietnamese mobile numbers to `0xxxxxxxxx`, dates written day first to
   `YYYY-MM-DD` (two-digit years: above 26 is 19xx), province spellings to one form, amounts ("12.500.000",
   "12,5tr", "500k", "1.250.000đ") to whole đồng, names capitalised per word.
4. **A value an action cannot read is flagged, not guessed**: "0912345" (missing digits), "khoảng 5 triệu",
   "Thủ Đức" (a district, not a province), "15/13/1990" stay as typed and are listed with their row numbers.
5. **Code removes empty rows and repeated customers** (same phone number after cleaning) and lists which row was
   kept for each removed one.

## What the code guarantees (tests in `src/lib.rs`)

- Each action reads the usual Vietnamese formats, and rejects impossible values (31 February, short numbers).
- With the right plan, on three generated spreadsheets, every cleanable cell equals its known clean value, every
  unreadable value is flagged, every repeated customer is found, and no other row is removed.
- An action that fails on most of a column is refused and the column is left alone.
- The model's answer is checked against the schema; an invented action ("run_python") is rejected.

## Run it

```sh
cargo run --release -p data-cleaner                   # needs a model, see ../README.md#models
cargo run --release -p data-cleaner -- --rows 1000    # bigger spreadsheets
cargo test -p data-cleaner                            # no model needed
```

## Measured

On 24 December 2026 with `qwen3:4b-instruct` on Ollama, three generated spreadsheets of 300 rows with shuffled
columns and header names in Vietnamese or English ("SĐT", "Mobile", "Ngày SN", "DOB", "City"…), 14 s:

- **21 of 21** columns given the expected action; no action refused.
- **5.751 of 5.751** cleanable cells equal to the known clean value after cleaning; **66 of 66** unreadable values
  flagged and left as typed; **49 of 49** repeated customers removed, none wrongly.
- The first run failed on all three spreadsheets: the model wrote an explanation instead of JSON because the demo
  did not pass the schema to the model. With the schema passed (as every other demo does), it answered in 14 s.

## Limits

- The generated spreadsheets contain the formats the actions were written for, plus about 1% of formats nobody
  planned. Real files will have more of the second kind; the flagged list is where you see them, and it is the
  part a person must read.
- Two-digit years and day-first dates are a convention, not a fact: a file exported from software that writes
  month first will be read wrongly unless the plan says `date_year_first` or a person checks a sample.
- Repeated customers are matched by phone number only. Matching by name and address needs the kind of review in
  [duplicate-finder](../duplicate-finder).

Synthetic data only: the people, phone numbers and emails are generated.
