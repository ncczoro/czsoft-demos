# Who to send the offer to (AI solution 60)

Marketing sends a discount to the customers most likely to buy, sees that many of them buy, and calls the
campaign a success. Most of them would have bought at full price. The customers worth a discount are the ones it
changes, and no model of who buys can find them.

## How it works

1. It learns from one test campaign in which a random half of the customers did not get the offer.
2. Before learning, both halves are compared. If they were different people to begin with, the data is refused.
3. Two models are trained, one per half. For each customer, the difference between them is what the offer
   changes.
4. The offer goes to a customer only when the extra orders it should bring are worth more than the discount and
   the message.

## What the code guarantees (tests in `src/lib.rs`)

- A campaign for which marketing chose the customers is refused, with the features that give it away.
- A hesitant bargain hunter ranks above a loyal customer, although the loyal one is more likely to buy.
- On generated data, the chosen customers earn more than mailing everyone or the likeliest buyers.

## Run it

```sh
cargo run --release -p campaign-uplift            # no model needed
cargo run --release -p campaign-uplift -- --eval  # ten generated campaigns
cargo test -p campaign-uplift                     # tests: no model, no network
```

## Measured

On 28 December 2026, averages over ten generated campaigns: trained on a random test with 20,000 customers, applied to
20,000 others. Margin 30 per order, discount 8, message 0.10.

| Offer sent to                      | Customers | Extra orders | Extra profit |
| ---------------------------------- | --------- | ------------ | ------------ |
| everyone                           | 20,000    | +13          | −31,442      |
| the likeliest buyers, same number  | 5,333     | −424         | −28,316      |
| **this demo**                      | 5,333     | +670         | +9,659       |
| if the truth were known            | 5,485     | +704         | +10,222      |

On average the offer changes nothing here (+13 orders), which a simple report would call a failed campaign. A first
version was given the exact combinations of features that the generator uses and reached 98% of the possible profit;
that was not a fair test, so the model now gets every product of two features and has to find them.

## Limits

- It needs a random test first, with thousands of customers in each half. Without one, nobody can know what the
  offer changed.
- In the generated data the offer helps some customers and harms others about equally. In real campaigns the
  differences are often smaller.
- People change: repeat the random test with a small group in every campaign.

Synthetic data only: every company, person and number here is invented.
