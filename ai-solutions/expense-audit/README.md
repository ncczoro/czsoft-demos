# Expense claim audit (AI solution 27)

An accountant checking a quarter of expense claims looks for the same handful of problems: amounts over the
policy limit, missing invoices, the same invoice claimed twice, a purchase split into small claims to stay under
the approval limit, and amounts that look invented. This demo checks every claim against those rules and gives a
reason for each flag. No language model: these are rules a company writes down, and code applies them exactly.

## How it works

| Rule                    | Check                                                                                    |
| ----------------------- | ---------------------------------------------------------------------------------------- |
| Over the limit          | Meals 300,000 đ (Hà Nội, TP.HCM) or 200,000 đ elsewhere; hotels 1.2 M / 0.8 M a night     |
| No invoice              | Over 200,000 đ without an e-invoice number                                               |
| Claimed twice           | Same invoice (typed differently counts: `1c26tgr 1234` = `1C26TGR-00001234`) by the same person, or same vendor, amount and day with no invoice to tell them apart |
| Invoice reused          | The same invoice on another person's claim                                               |
| Split claims            | Two or more claims at one vendor within two days, each under the 5 M approval limit, together over it |
| Round amounts           | A person's count of amounts that are multiples of 50,000 đ would happen by chance less than once in 10,000, given colleagues' rate (binomial tail, at least 5%) |

The limits are examples; use your company's policy and check the tax rules that apply to you.

## What the code guarantees (tests in `src/lib.rs`)

- Invoice numbers typed with different case, spaces or leading zeros match; different numbers do not.
- Daily taxi rides with the same fare are not duplicates; a resubmitted invoice is.
- Every planted problem in a generated quarter is found, with at most two honest claims flagged per rule.

## Run it

```sh
cargo run -p expense-audit              # a generated quarter, seed 2026
cargo run -p expense-audit -- --seed 1
cargo test -p expense-audit
```

## Measured

On 24 December 2026, generated quarters of 763–817 claims from 20 people (seeds 2026, 1, 2, 3), with planted
problems: 15 over the limit, 20 without invoice, 10 resubmitted invoices, 5 invoices reused by someone else, 6
split purchases (15 claims) and one person inventing round amounts (11–24 claims).

Every planted problem was found on every seed. Honest claims flagged: none, except on seed 1, where 4 honest
supply purchases at one shop within two days added up to more than the approval limit. That is the split rule
doing its job; a person decides.

The interesting number is what the rules do not flag. The rule many expense tools use for duplicates, "same
person, vendor and amount within 30 days", flagged **304–323 honest claims** per quarter, nearly all daily taxi
rides with the same fare, to find the same 10 resubmissions.

These rules find what they were written to find, so finding all planted problems is expected; the test is the
honest claims they leave alone.

## Limits

- Fraud adapts: someone who knows the round-amount check will type 187,000. Rotate checks, and sample claims for
  a person to read in full.
- Checking an invoice against the tax authority's e-invoice records, and the receipt photo against the claim, are
  the next steps; both need real systems, not this demo.
- Each flag is a question for a person, not an accusation.

Synthetic data only: people, vendors, invoices and amounts are invented.
