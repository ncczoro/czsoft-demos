# Energy savings, weather aside (AI solution 81)

Whoever pays for new windows, a heat pump or a better control wants to know what it brought. Comparing two bills
compares two winters. Savings contracts and grants need a number that stands up to questions, and the usual
answer is a consultant's spreadsheet that nobody can repeat.

## How it works

1. It takes a year of days: average temperature outside, energy used, open or closed.
2. It finds below which temperature the building heats and above which it cools, and how much per degree.
3. It works out what the old building would have used in the new weather. The difference is the saving.
4. The margin counts that neighbouring days are alike: thirty days in a row are not thirty separate proofs.

## What the code guarantees (tests in `src/lib.rs`)

- No saving without a margin, and "not proven" when the margin is larger than the saving.
- Heating and cooling are only included when they earn their place in the numbers.
- Days far above the expectation are listed one by one, with how much was too much.

## Run it

```sh
cargo run --release -p energy-baseline                          # an invented school with new windows
cargo run --release -p energy-baseline -- before.csv after.csv  # your own: outside,kwh,open per day
cargo run --release -p energy-baseline -- --eval                # 1,500 invented buildings
cargo run --release -p energy-baseline -- --check comstock.csv  # 100 public buildings; prepare.py makes the file
cargo test -p energy-baseline                                   # tests: no model, no network
```

## Measured

On 28 December 2026.

**Buildings somebody else has worked out.** [ComStock](https://comstock.nlr.gov/) by the US National Laboratory of the
Rockies (formerly NREL) simulates commercial buildings with and without a renovation in the same weather, so the true
saving is known. We took the 100 buildings that ship with [OpenDSM](https://github.com/opendsm/opendsm), added the hours
up to days, learned from every second week and judged the renovation in the others. It saves 37.9% on average, from 7.9%
to 62.5%.

| Error of the saving, in points of the use | In the middle | Worst tenth | At most |
| ----------------------------------------- | ------------- | ----------- | ------- |
| this program                              | 1.8           | 3.6         | 5.0     |
| the average day, weather ignored          | 3.1           | 5.6         | 7.6     |

The truth lay within the margin for 98 of 100 buildings; the margin is meant to hold for 90. Both halves of the test saw
the same winter, which flatters the average day.

**Invented buildings**, 500 per line, with a second year that is colder or warmer:

| Measure          | Really saved | Error here | Error comparing bills | Within the margin | Saving proven | Bill went up |
| ---------------- | ------------ | ---------- | --------------------- | ----------------- | ------------- | ------------ |
| none             | 0%           | 0.6 points | 5.0 points            | 94.0%             | 3.0%          | 51.2%        |
| 10% less heating | 3.3%         | 0.6 points | 5.0 points            | 95.0%             | 93.2%         | 27.8%        |
| 20% less heating | 6.8%         | 0.6 points | 5.0 points            | 95.4%             | 100%          | 10.0%        |

Days without a fault set off 0.1 waste alarms a year.

## Limits

- It knows weather and opening days only. If the building got a new tenant, that is counted as a saving or a
  loss.
- It needs about a year of daily values from before the measure.
- For contracts under a standard such as IPMVP, an expert has to sign.

The buildings in the program are invented. ComStock is published under CC BY 3.0 US and is not part of this
repository.
