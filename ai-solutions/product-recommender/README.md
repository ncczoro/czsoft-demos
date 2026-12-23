# Bought together, and what to suggest next (AI solution 18)

"Frequently bought together" boxes and "you may also need" e-mails raise basket size when the suggestions make
sense (a coffee filter with coffee), and annoy when they do not. This demo builds both from order baskets alone,
and measures them against the honest baseline: just show the best-sellers. No language model.

## How it works

1. **Bought together.** For each pair of products: how many orders contain both, and the lift (how many times
   more often they share a basket than if customers picked independently). Pairs need at least 20 shared orders
   and a lift above 1.1, so coincidences and "everyone buys noodles" pairs do not show.
2. **Suggestions for a customer.** Products are similar when the same customers buy them (cosine similarity over
   buyers). A customer's suggestions are the products they have never bought that are most similar to what they
   have.
3. **Measured against best-sellers.** For each customer, hide their last order; from earlier orders, suggest five
   products; count a hit if the customer then bought one of them for the first time.

## What the code guarantees (tests in `src/lib.rs`)

- Coffee is shown with condensed milk and a phin filter, never with nappies, and every pair shown has lift above 1.
- A pair seen in only one order is not shown.
- On held-out orders, similarity-based suggestions hit more often than best-sellers.

## Run it

```sh
cargo run --release -p product-recommender   # "bought with" lists for four products, and hit rates
cargo test -p product-recommender
```

## Measured

On 24 December 2026, 16,000 generated orders from 2,000 customers:

- Bought with Giấy A4: Mực máy in (lift 4.4×) and Bút bi (4.0×). With Tã em bé: Khăn ướt (4.0×) and Sữa bột
  (3.8×). With Mì gói only Trứng gà passes (1.2×): both sell so much that most of their overlap is chance.
- Held out last orders (1,204 customers who bought something new): top 5 suggestions contained a product they then
  bought for the first time **75.6%** of the time, against **73.3%** for best-sellers; top 3: 57.1% against 55.3%.

The gain over best-sellers is small on this data because a few products (rice, noodles, eggs) dominate every
basket. Best-sellers are a strong baseline; a recommender that cannot beat them is not worth running. The clearer
win is relevance in the "bought with" box.

## Limits

- New products have no history (cold start): show them by category until they sell.
- Lift ignores order: "bought later" (printer, then ink a month on) needs sequences, not baskets.
- Hit rate is a proxy. The real test is an A/B test on basket size.

Synthetic data only: all orders are generated.
