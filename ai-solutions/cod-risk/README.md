# COD refusal risk (AI solution 28)

Many Vietnamese online orders are paid cash on delivery (COD), and some customers refuse the parcel at the door.
The shop pays shipping both ways and handling. A common answer is to ask every new customer for a deposit, which
also turns away honest customers who will not pay first. This demo estimates each order's refusal chance and asks
for a deposit only when the expected profit says it pays. No language model.

## How it works

1. **Signals the shop already has**: new customer, past orders and refusals, order value, remote province, order
   placed between 0:00 and 5:00, phone number not valid, no house number or street, ordered by chat, discount.
2. **Logistic regression** trained on 14,000 past orders estimates the refusal chance of each of 6,000 new ones,
   with the three signals that raise it most ("share of past orders refused, ordered 0:00–5:00, remote province").
3. **Decision by expected profit**, not by a risk cut-off:
   - COD: `(1 − p) × margin − p × 70,000 đ` (shipping both ways and handling);
   - deposit: honest customers buy 75% of the time, would-be refusers 15% of the time (they paid, so they keep the
     parcel), and nothing is lost on the rest.
   Margin is 25% of the order value. All four numbers are examples: put in your own.

## What the code guarantees (tests in `src/lib.rs`)

- A deposit is chosen at a 60% refusal chance and not at 5% for the same order.
- On generated orders, the model's AUC is within 0.02 of the rule that generated the data, and its policy earns
  more than shipping everything COD and more than asking every new customer for a deposit.

## Run it

```sh
cargo run --release -p cod-risk              # two shops: large and small orders
cargo run --release -p cod-risk -- --seed 1
cargo test -p cod-risk
```

## Measured

On 24 December 2026, three seeds (2026, 1, 2). Refusals come from a hidden rule the model never sees; the AUC of
that rule is the best any model could reach on this data.

**Orders of 90,000–2,500,000 đ** (12.3–12.7% refused; model AUC 0.729–0.746, hidden rule 0.732–0.750):

| Policy                          | Profit on 6,000 orders | Refused parcels shipped | Honest customers asked first |
| ------------------------------- | ---------------------- | ----------------------- | ---------------------------- |
| Ship everything COD             | 1,600–1,620 M đ        | 740–762                 | 0                            |
| Deposit from every new customer | 1,488–1,508 M đ        | 240–273                 | 2,175–2,229                  |
| Deposit when it pays (model)    | 1,604–1,623 M đ        | 655–660                 | 164–192                      |
| Knowing who will refuse         | 1,692–1,711 M đ        | 0                       | 0                            |

**Orders of 90,000–400,000 đ** (8.4–8.7% refused; model AUC 0.742–0.748, hidden rule 0.744–0.755):

| Policy                          | Profit on 6,000 orders | Refused parcels shipped | Honest customers asked first |
| ------------------------------- | ---------------------- | ----------------------- | ---------------------------- |
| Ship everything COD             | 296–300 M đ            | 506–524                 | 0                            |
| Deposit from every new customer | 288–291 M đ            | 165–175                 | 2,312–2,388                  |
| Deposit when it pays (model)    | 303–306 M đ            | 306–327                 | 687–858                      |
| Knowing who will refuse         | 338–340 M đ            | 0                       | 0                            |

What this shows, on this data:

- **Asking every new customer for a deposit loses money**: 7% of profit on large orders and about 3% on small ones,
  because most new customers are honest and a quarter of them walk away.
- **The model adds little when margins are large** (+0.2–0.4%): a refused parcel costs 70,000 đ, much less than
  the margin on a 1.3 M đ order, so shipping is usually right. On small orders it adds 2.0–2.4% and ships 37–40%
  fewer parcels that come back.
- The gap to "knowing who will refuse" (5–12%) is the limit of the signals, not of the model: its AUC is within
  0.01 of the rule that generated the data.

## Limits

- Real refusal patterns differ by shop, category and season; retrain on your own orders and check the AUC on the
  most recent month, not a random split.
- Signals such as province and phone network can act as proxies for groups of people. Check who ends up asked for
  deposits before using a score.
- A customer asked for a deposit should be told why in plain words, and a person should handle complaints.

Synthetic data only: orders, customers and outcomes are generated.
