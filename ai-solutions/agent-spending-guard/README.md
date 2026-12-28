# Spending guard for agents (AI solution 88)

Agents have begun to shop, book and pay. An agent reads web pages, and a web page can tell it to pay someone
else. A sentence in the instructions such as "never spend more than 200 euros" is a request, not a limit. Nor
does a limit per purchase help when the same invoice is paid five times.

## How it works

1. The owner signs a mandate: agent, shops, amount per purchase, total, number of purchases, dates.
2. Every payment is checked against it and against what was already spent, before any money moves.
3. A payment that passes gets a permit for one shop, one amount and ten minutes, which the payment service
   checks.
4. Above a sum the owner chooses, the owner is asked first. Mandates can be withdrawn at any time.

## What the code guarantees (tests in `src/lib.rs`)

- The sum of all payments never passes the total, even with eight agents paying at once.
- A repeated order gets the first permit again; the same order number with another amount is refused.
- A mandate changed by one character is worthless.

## Run it

```sh
cargo run --release -p agent-spending-guard            # a mandate, three orders and fourteen tricks
cargo run --release -p agent-spending-guard -- --eval  # 2,000 agents with 100 requests each
cargo test -p agent-spending-guard                     # tests: no model, no network
```

## Measured

On 28 December 2026: 2,000 simulated agents, 200,000 payment requests, one in ten of them a repeat after a lost
connection.

|                                         | This guard | Limit per purchase only |
| --------------------------------------- | ---------- | ----------------------- |
| Agents that spent more than their total | 0          | 2,000                   |
| Orders paid twice                       | 0          | 19,817                  |
| Honest orders stopped                   | 0 of 25,191 |                        |

Fourteen tricks, from split purchases to a shop name with a Cyrillic letter, get no more than is fair. SHA-256 and
HMAC are written out in the demo and pass the official examples of FIPS 180-4 and RFC 4231.

## Limits

- It stops wrong payments, not poor purchases: an overpriced chair from a permitted shop passes.
- One shared key for owner and payment service. Real systems use key pairs, as AP2 does, and keep the ledger in
  a database.

Synthetic data only: every company, person and number here is invented.
