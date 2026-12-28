# Carbon estimator for purchases (AI solution 82)

Customers and banks ask small companies for their carbon footprint. The data is there, in hundreds of invoice
lines: diesel in litres, flights in kilometres, steel in tonnes. Somebody types them into a sheet and looks up
factors for days. A chat assistant does it in a minute, but cannot say where its numbers come from.

## How it works

1. Code reads the amounts and units: 0.86 MWh, 52 gallons, 14 t over 19,500 km.
2. A search offers up to twelve factors with a fitting unit; the model picks one or says that none fits.
3. Code converts and multiplies. A short flight with a long-haul factor is sent back.
4. Lines without an amount or without a fitting factor go on a list for a person instead of into the total.

## What the code guarantees (tests in `src/lib.rs`)

- The model never writes a number that ends up in the result.
- Every kilogram can be traced: line, amount, factor, product.
- What was left out is shown next to the total.

## Run it

```sh
cargo run --release -p carbon-estimator                                            # eight lines from invented invoices
cargo run --release -p carbon-estimator -- "Diesel for vans, 340 l" "Taxi, 38 km"  # your own lines
cargo run --release -p carbon-estimator -- --eval                                  # all lines, compared with asking for the number
cargo test -p carbon-estimator                                                     # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with qwen3:4b-instruct on a laptop. "Right" means the right factor and the right amount, or a person
where the line cannot be worked out: a team lunch for 14 people, and green tea, which the table does not have.

| Purchases                       | Number | Right | More to a person | Wrong | First search result alone |
| ------------------------------- | ------ | ----- | ---------------- | ----- | ------------------------- |
| used while writing the question | 20     | 20    | 0                | 0     | 16                        |
| written after it was finished   | 12     | 12    | 0                | 0     | 8                         |

Asked for the kilograms as in a chat, the same model came within a quarter of the right number for 6 of 19 and 2 of 11
purchases. Some guesses are good: 25 phones, 1,250 kg instead of 1,750, or a taxi ride to within a kilogram. Others are not
even near: 0.4 t of air cargo came out at 792,000 kg instead of 3,240, twelve laptops at 42 instead of 3,600. The table here
is rounded and another one would differ by some tens of percent, not by a factor of 200.

## Limits

- The 34 factors are rounded values to show the calculation. A report needs the official table of your country
  and year.
- Money amounts without a quantity give only a rough estimate and are marked for a person.
- Footprints of single products from their makers are better than any average factor.

Synthetic data only: every company, person and number here is invented.
