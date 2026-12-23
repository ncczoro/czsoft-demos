# Reorder points per product (AI solution 22)

"Reorder when there are 7 days left, order a month's worth" is easy to follow and wrong for most products: too
much rice sits in the warehouse, and the imported milk powder still runs out because its supplier takes three
weeks, give or take one. This demo sets a reorder point and an order size per product from its own numbers and
tests both policies over a simulated year. No language model.

## How it works

1. **Safety stock** = z × √(L·σd² + d²·σL²), where d and σd are daily demand and its spread, L and σL the
   supplier's lead time and its spread, and z = 1.645 for a 95% chance of not running out in an order cycle.
2. **Reorder point** = d × L + safety stock: order when stock plus what is already ordered falls to it.
3. **Order size** = EOQ = √(2 × yearly demand × cost per order / yearly holding cost per unit), balancing
   delivery costs (250,000 đ per order) against holding stock (25% of its value a year).
4. **Simulation.** 365 days, 20 runs per product, random demand and random lead times, for both policies:
   fill rate (share of demand served), stockout days, average value of stock on hand.

## What the code guarantees (tests in `src/lib.rs`)

- z matches the normal table (1.645 at 95%, 2.326 at 99%).
- A product with an unreliable three-week supplier gets more than three times the days of cover of a steady
  local product.
- On the erratic import, the statistical policy serves over 97% of demand, at least 5 points more than the rule
  of thumb; on steady rice it serves over 98% while holding less stock.

## Run it

```sh
cargo run --release -p reorder-points   # both policies for eight products
cargo test -p reorder-points
```

## Measured

On 24 December 2026, eight generated products, 20 simulated years each:

- All products: fill rate **98.1% → 99.9%**, average stock value **262.6 → 206.6 million đồng** (−21%).
- Imported milk powder (6 ± 3 a day, lead time 21 ± 6 days): fill rate 70.0% → 99.6%, stockout days 109 → 2, at
  the price of more stock (31.6 → 59.0 million đồng).
- Rice (40 ± 6 a day, 3 days): same 100% fill rate with 83.5 → 32.6 million đồng of stock.

The policy moves money from products that do not need stock to those that do.

## Limits

- Demand is treated as steady with noise; seasonal products need the forecast from solution 21 instead of a
  flat average.
- Minimum order quantities, pallet sizes and supplier discounts change the order size; add them as constraints.
- Lead-time spread is the number suppliers rarely give. Record order and delivery dates for a few months first.

Synthetic data only: products, demand and lead times are generated.
