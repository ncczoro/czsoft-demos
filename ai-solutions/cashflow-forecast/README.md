# 13-week cash forecast (AI solution 29)

The usual cash forecast is a spreadsheet that assumes every customer pays on the due date. They do not: some pay
early, some late, one pays only on its monthly payment run, and nearly everyone pays slower around Tết, the same
weeks payroll and the 13th-month bonus go out. This demo forecasts cash for 13 weeks from each customer's own
payment history and gives a range instead of one number. No language model.

## How it works

1. **Payment habits from history.** For each customer, the delays (paid date minus due date) of invoices paid in
   the last 180 days; for invoices due from three weeks before to one week after Tết, the delays seen in last
   year's Tết window instead.
2. **What is known**: open invoices, expected new invoices (each customer's average over 26 weeks, varying as
   much as their invoices did), payroll on the 5th, rent on the 1st, VAT on the 20th, suppliers 30 days after each
   sale, and a 13th-month bonus a week before Tết.
3. **2,000 simulated quarters**: each invoice's payment day drawn from its customer's delays. The 10th, 50th and
   90th percentile of cash at each week's end are reported, next to the due-date spreadsheet.
4. **Backtest**: six forecasts made at four-week steps from 28 September 2026, compared with what "really"
   happened in the generated data.

## What the code guarantees (tests in `src/lib.rs`)

- The Tết window covers 21 days before to 7 days after; the monthly payment run lands on the 25th.
- On a generated history, actual cash falls inside the 10–90% range in at least 8 of 13 weeks, and the median is
  closer to actual cash than the due-date sheet.

## Run it

```sh
cargo run --release -p cashflow-forecast            # seed 2026
cargo run --release -p cashflow-forecast -- --seed 1
cargo test -p cashflow-forecast
```

## Measured

On 24 December 2026, eight generated customers (two years of weekly invoices, 30-day terms, habits from 4 days
early to 30 days late, one getting 15 days later each year, one paying on a monthly run). Forecast from 28
December 2026 with 8.0 billion đ in the bank, billion đ at each week's end, seed 2026:

| Week ending | 10%  | 50%  | 90%  | Due-date sheet | Actual |
| ----------- | ---- | ---- | ---- | -------------- | ------ |
| 2027-01-31  | 0.9  | 1.7  | 2.3  | 7.5            | 1.4    |
| 2027-02-07  | −2.5 | −1.7 | −0.9 | 4.7            | −2.1   |
| 2027-02-14  | −1.5 | −0.6 | 0.3  | 5.7            | −1.4   |
| 2027-02-21  | −0.2 | 0.9  | 2.2  | 6.4            | −0.0   |
| 2027-03-07  | −1.8 | −0.3 | 1.2  | 4.7            | −2.1   |

The due-date sheet shows 4.7 billion đ in the Tết week; the bank account was 2.1 billion đ short.

Across six forecasts (78 week-ends) on each of four seeds (2026, 1, 2, 3):

| Measure                                     | Seed 2026 | Seed 1 | Seed 2 | Seed 3 |
| ------------------------------------------- | --------- | ------ | ------ | ------ |
| Median's average miss (billion đ)           | 0.9       | 1.0    | 1.3    | 0.9    |
| Due-date sheet's average miss (billion đ)   | 4.9       | 5.1    | 5.3    | 5.2    |
| Weeks that really ended below zero          | 4         | 4      | 3      | 5      |
| … of which the 10% line was below zero      | 4         | 4      | 3      | 5      |
| … of which the due-date sheet was positive  | 4         | 4      | 3      | 5      |
| Actual cash inside the 10–90% range         | 76%       | 68%    | 51%    | 76%    |

**The range is too narrow**: it should hold actual cash 80% of the time and held it 51–76%. It treats each
invoice's delay as independent and draws from only 180 days of history, so it misses a customer drifting later
and the weeks when one large customer's payment run slips a month. Read the 10% line as "likely", not "worst
case".

## Limits

- New customers, lost customers, price changes and one-off deals are not in the history; add them by hand.
- Loans, credit lines and capital spending belong in the outflows; they are left out here.
- The payroll, rent, VAT and bonus dates and amounts are examples.

Synthetic data only: customers, invoices and payments are generated.
