# Privacy request desk (AI solution 96)

"Please send me everything you have stored about me." The law gives a month, in California 45 days. Then
somebody searches the customer list, the shop, the invoices and the ticket system for the name, copies what they
find, and misses the guest order with another address. Or worse: sends the data of a second customer with the
same name.

## How it works

1. The model says what is asked: a copy, deletion, a correction, no advertising, or something else.
2. Code starts from the address the mail came from and follows customer numbers, phones and orders from system
   to system. A name alone never links two records.
3. What the sender only claims, such as another address, is listed but waits for proof.
4. In the copy, other people are blacked out; at deletion, invoices are locked until the tax deadline has
   passed.

## What the code guarantees (tests in `src/lib.rs`)

- Every record in the reply shows which number or address linked it.
- An answer of the model that cannot be read counts as a request, so no deadline is lost.
- Nothing is sent or deleted by the program. A person checks the list and does it.

## Run it

```sh
cargo run --release -p privacy-request-desk                                                   # four mails with records and deadlines
cargo run --release -p privacy-request-desk -- --from a.keller@post.example "Delete my data"  # your own mail
cargo run --release -p privacy-request-desk -- --json                                         # the file entry for each request
cargo run --release -p privacy-request-desk -- --eval                                         # 17 mails, compared with a search for the name
cargo test -p privacy-request-desk                                                            # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with qwen3:4b-instruct on a laptop. Four invented systems with customers who share names, phones and
addresses.

| Mails                           | Request understood | Exactly the right records | Records of other people | Right with a search for the name | Records of other people |
| ------------------------------- | ------------------ | ------------------------- | ----------------------- | -------------------------------- | ----------------------- |
| used while writing the question | 9 of 9             | 9 of 9                    | 0                       | 0 of 9                           | 19                      |
| written after it was finished   | 6 of 8             | 8 of 8                    | 0                       | 1 of 8                           | 7                       |

The two misunderstood mails: "How do I get off your mailing list?" was taken for a deletion, and an offer to buy
advertising space for a wish to get no advertising. Both land on the desk of a person, who sees the mail next to the
answer of the model.

## Limits

- Black bars cover known names, addresses and phones. A nickname or "my neighbour with the red car" stays, so
  somebody reads the copy.
- Ten years for invoices is an example. Each country has its own periods and its own exceptions.
- Records of other people that mention the sender, such as a complaint by a neighbour, are not searched yet.
- It is a tool for the desk, not legal advice.

Synthetic data only: every company, person and number here is invented.
