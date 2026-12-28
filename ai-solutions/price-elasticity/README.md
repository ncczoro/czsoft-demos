# Price elasticity and price suggestions (AI solution 59)

A shop raises the price of a toy in December, sales go up, and the spreadsheet concludes that higher prices sell
more. Prices move together with seasons, promotions and stock, so comparing sales before and after a change
gives answers that are far off. And most products change price only a few times a year, too seldom to learn much
from one of them alone.

## How it works

1. Weekly sales of each product are explained by its price, its promotions and what the rest of its category
   sold that week. Weeks in which stock ran out are left out.
2. Products borrow from their category: an uncertain estimate is pulled towards the category's average, a
   certain one hardly moves.
3. For each product, prices within 10% of today's are compared by expected profit, given its cost.
4. A change is suggested only if profit rises at both ends of the 80% interval. Otherwise the answer is to keep
   the price, with the reason.

## What the code guarantees (tests in `src/lib.rs`)

- On ten generated shops, sharing within the category is closer to the truth than the shortcut and than each
  product alone, every time.
- A suggestion never moves a price by more than 10% or below cost.
- A product whose price never changed gets no estimate instead of an invented one.

## Run it

```sh
cargo run --release -p price-elasticity            # no model needed
cargo run --release -p price-elasticity -- --eval  # 20 generated shops, each method against the truth
cargo test -p price-elasticity                     # tests: no model, no network
```

## Measured

On 28 December 2026, averages over 20 generated shops with 40 products in four categories and two years of weekly sales
each. The truth is known because the shops are generated.

| Method                                              | Elasticity off by | Prices changed | Of those, losing | Profit |
| --------------------------------------------------- | ----------------- | -------------- | ---------------- | ------ |
| Sales against price                                 | 0.99              | 33.4           | 11.2             | +3.4%  |
| Each product with season, promotions and stock      | 1.64              | 34.0           | 9.5              | +3.8%  |
| The same, sharing within the category               | 0.47              | 31.8           | 5.2              | +5.0%  |
| **The same, only where the gain is sure** (this demo) | 0.47            | 22.5           | 2.0              | +4.6%  |
| The truth known                                     | 0                 | 32.6           | 0                | +6.5%  |

The second row surprised us: correcting for season and promotions makes the estimate of a single product worse, because
so little of its price history is left to learn from. The correction pays off only once products share information.
Leaving out unsure changes gives up 0.4 points of profit and avoids 3 of 5 losing ones.

## Limits

- A few suggestions still lose money: 2 of 23 on average. Try a change in some shops or for a few weeks before
  making it everywhere.
- Competitors' prices, and customers who switch to another product of the same shop, are not in the model.
- The generated world follows the same kind of formula as the model, which flatters it.

Synthetic data only: every company, person and number here is invented.
