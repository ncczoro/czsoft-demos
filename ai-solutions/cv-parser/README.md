# CV parser and shortlist (AI solution 32)

A recruiter with 200 CVs for one opening reads each for the same few facts: contact details, where the person
worked and for how long, which tools they used, and their degree. This demo turns CVs into checked profiles and a
shortlist with reasons. Birth date, gender, marital status, hometown, ethnicity, religion, ID numbers and similar
lines are removed before anything reads the CV, so they cannot influence the shortlist.

## How it works

| Part                                        | Done by | Why                                                                                     |
| ------------------------------------------- | ------- | --------------------------------------------------------------------------------------- |
| Remove sensitive lines                       | Code    | Must happen first, every time                                                            |
| E-mail and phone                            | Code    | Fixed formats (`0912.345.678`, `+84 987 654 321`)                                        |
| Job date ranges and months                  | Code    | `03/2021 - nay`, `T5/2016 – hiện tại`, `Tháng 9/2020 đến tháng 6/2023`, `2019 - 2022`     |
| Skills and years per skill                  | Code    | A list of names and tools (Django → Python, MySQL → SQL); overlapping jobs counted once |
| Degree level                                | Code    | Few fixed words (cử nhân, kỹ sư, thạc sĩ, B.Sc. …)                                       |
| Job title, company, role, school            | Model   | Free text; title, company and school must be copied from the CV, and code checks they are |
| Shortlist                                   | Code    | The opening's rules: 3 years of Python, SQL, a bachelor's degree                         |

Years given without months ("2019 – 2022") count from July to June, so two years here; a person checks those.

## What the code guarantees (tests in `src/lib.rs`)

- Birth date, gender and hometown lines never reach the parser.
- Date ranges in four formats; overlapping jobs are not counted twice.
- Contacts, job blocks, skills, months and degree level are read without a model.
- A job title the model did not copy from the CV is dropped and shown as "?".
- The shortlist decision for each sample CV.

## Run it

```sh
cargo run --release -p cv-parser   # needs a model, see ../README.md#models
cargo test -p cv-parser            # no model needed
```

## Measured

On 24 December 2026 with `qwen3:4b-instruct` on Ollama, six sample CVs (five Vietnamese, one English; developers,
an accountant, a data analyst, a sales lead), 27 s:

- Roles right **12 of 12** jobs; companies copied exactly **12 of 12**; no title, company or school failed the
  copy check.
- First run, the model was also asked for the degree level from a list: it answered "none" for **all six** CVs.
  The degree words are few and fixed, so code reads them now (6 of 6).
- Shortlist decisions 6 of 6, each with its reasons ("Python 1.6 years; needs 3 years of Python").
- Removed before reading: 1–3 lines per CV (birth date, gender, hometown, marital status, ethnicity, religion,
  height).

Six CVs written for this demo are a small test; the parsing rules were written while looking at them.

## Limits

- PDF and Word CVs need text extraction first; scanned CVs need OCR (see the form extractor, solution 5).
- The skill list decides what counts: keep it with the recruiter, and show candidates what was read.
- A shortlist is a suggestion for a person. Vietnam's Labour Code bans discrimination by gender, age, marital
  status, ethnicity, religion and more (Bộ luật Lao động 2019, Điều 8); removing those lines helps but does not
  remove every proxy (a school, a gap year). Personal data in CVs falls under Vietnam's personal data rules: keep
  it only as long as the hiring needs it.

Synthetic data only: the people, companies, schools and contact details are invented.
