# Dates and amounts from anywhere (AI solution 100)

A supplier list from America, opened in Europe, turns 3 April into 4 March and keeps 13 April as text. Nobody
notices until the goods are late. With amounts it is worse: 1.234 is a price in Boston and a thousand times as
much in Berlin. Most libraries pick one reading and say nothing.

## How it works

1. Collects every reading a text allows, in digits, with month names, in Chinese, Japanese and Korean form.
2. A country, if it is known, decides between them. If the text contradicts the country, the text wins.
3. Knows which currencies have no cents: 25.000 ₫ can only be twenty-five thousand.
4. Signs with several currencies, such as $, ¥ and kr, are decided by the country or asked about.

## What the code guarantees (tests in `src/lib.rs`)

- Where two readings are possible, the answer is a question with both values.
- A day that does not exist is no date, and 12,34,56 is no amount.
- Digits in Arabic, Hindi or full-width form are read like any other.

## Run it

```sh
cargo run --release -p intl-formats                                       # fifteen texts
cargo run --release -p intl-formats -- "3.4.2026" "1.234 €" --country DE  # your own
cargo run --release -p intl-formats -- --check babel.tsv                  # country, kind, text and truth; prepare.py makes the file
cargo test -p intl-formats                                                # tests: no model, no network
```

## Measured

On 28 December 2026. The texts were written by another program, [Babel](https://github.com/python-babel/babel) 2.19
with the data of Unicode CLDR: 400 dates in four styles and 400 amounts for each of 26 countries.

|                          | Right  | Asks  | Wrong | Not read |
| ------------------------ | ------ | ----- | ----- | -------- |
| Dates, country known     | 10,400 | 0     | 0     | 0        |
| Dates, country unknown   | 9,031  | 1,343 | 0     | 26       |
| Amounts, country known   | 10,400 | 0     | 0     | 0        |
| Amounts, country unknown | 7,600  | 2,800 | 0     | 0        |

Every question offered the right value among its answers.

The first run got 136 dates of the known countries unread, all for want of a month name: Swedish, Danish, Norwegian,
Turkish and the Austrian "Jänner". Not one was read wrongly, then or now.

## Limits

- It reads one date or one amount at a time and does not find them in a letter.
- No times of day, no Buddhist or Islamic calendar, no amounts in words.
- Two-digit years are read as 1937 to 2036.

Synthetic data only: random dates and amounts.
