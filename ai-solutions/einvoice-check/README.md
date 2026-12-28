# E-invoice check before sending (AI solution 67)

Structured e-invoices are now required between businesses in Belgium and Poland, are being phased in in France
and follow in Germany from 2027. A receiving system refuses an invoice whose totals, VAT groups or tax numbers
break one of the rules of the European standard, and the refusal quotes a rule number that means nothing to the
person who has to fix it. This demo checks the invoice before it is sent and explains each problem in plain
words.

## How it works

1. A small XML reader takes in UBL invoices and credit notes. It refuses document type declarations, the way
   into known XML attacks.
2. Amounts are whole cents and unit prices keep six decimals, so no rounding error comes from the check itself.
3. 50 rules are checked in the order a person would fix them: who and when, lines, VAT groups, then the totals
   that build on each other.
4. Each finding has the official rule number, the figure on the invoice, the figure it should be, and what to
   change.
5. Where the official check tolerates a small difference in VAT, the demo gives a warning instead of an error.

## What the code guarantees (tests in `src/lib.rs`)

- A correct invoice written as UBL and read back is unchanged, to the cent, and raises no finding.
- Each of 14 kinds of mistake is reported under the right rule.
- Amounts such as "1,234.50", "1e5" or "12.345" are refused instead of guessed.
- Documents with a DOCTYPE, unknown entities or unclosed tags are refused.

## Run it

```sh
cargo run --release -p einvoice-check                                 # no model needed
cargo run --release -p einvoice-check -- invoice.xml                  # check your own file
cargo run --release -p einvoice-check -- --eval                       # 1,000 correct and 1,400 broken invoices
cargo run --release -p einvoice-check -- --official Invoice-unit-UBL  # the official unit tests, see the README
cargo test -p einvoice-check                                          # tests: no model, no network
```

## Measured

On 28 December 2026, against the European Commission's own unit tests for the standard, which are small invoices
marked with the rules that must pass or fail on them
([eInvoicing-EN16931](https://github.com/ConnectingEurope/eInvoicing-EN16931/tree/master/test/Invoice-unit-UBL),
licence EUPL 1.2, not copied here):

| Check                                                   | Result                                           |
| ------------------------------------------------------- | ------------------------------------------------ |
| Official verdicts on the 50 rules covered               | 305 of 305 agree (296 of 305 with the first version) |
| Official Peppol example invoices and credit note        | 10 of 10 pass                                    |
| Official EN 16931 example invoices                      | 10 of 17 pass; 7 break Peppol's line rule        |
| 1,000 generated correct invoices                        | 0 flagged                                        |
| 1,400 generated invoices with one planted mistake       | 1,400 caught by the right rule                   |

The first version was tested only on generated invoices and passed all of them. The official examples then showed
what the generator had left out: prices per 100 pieces, prices with four decimals, discounts on a line, credit notes
and tax representatives. The 7 examples that still fail contain lines whose quantity times price is not the line
amount; the base standard does not check that, Peppol does.

To repeat it, download the `Invoice-unit-UBL` folder and pass its path to `--official`.

## Limits

- It covers 50 rules. The standard has more, for example on code lists and payment details; the official
  validator remains the final word.
- Germany's XRechnung and France's formats add national rules that are not here.
- It checks that the invoice agrees with itself, not that the goods, prices or VAT treatment are right.

Synthetic data only: the generated companies, numbers and invoices are invented.
