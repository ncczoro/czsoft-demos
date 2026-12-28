# Supplier number and bank change check (AI solution 71)

A business that buys abroad collects bank accounts, VAT numbers, company codes and product codes in a dozen
formats. One wrong digit sends a payment back weeks later or stops goods at customs. Worse, the usual supplier
fraud is a polite email saying the bank account has changed, and the new number is perfectly valid. This demo
checks the numbers and holds the payment when the bank details are new.

## How it works

1. The kind of number decides the test: length, allowed characters, fixed parts such as the state code, then the
   check digits.
2. Covered: IBAN, LEI and product codes, plus tax or company numbers of Germany, France, Italy, Belgium, the
   Netherlands, Poland, Portugal, Austria, the United Kingdom, Switzerland, the United States (bank routing),
   Australia, India, Brazil, China, Japan and Vietnam.
3. Brazil's company numbers may contain letters since July 2026, and the check accepts both forms.
4. Before a payment, the bank details are compared with the ones on file. A new account, an account in another
   country than the supplier, or an account already used by another supplier holds the payment and says why.
5. A changed account is released only when someone confirms having called the supplier on a number they already
   had.

## What the code guarantees (tests in `src/lib.rs`)

- Documented examples of all 20 kinds of number pass, including Brazil's new letters-and-digits form.
- For IBANs and legal entity identifiers, every single wrong digit and every swap of neighbours is caught.
- A letter from another alphabet that only looks right, such as a Cyrillic В, is refused.
- A payment to a changed account is held until a person has confirmed the change.

## Run it

```sh
cargo run --release -p supplier-id-check                                                           # no model needed
cargo run --release -p supplier-id-check -- iban "GB82 WEST 1234 5698 7654 32"                     # check one number
cargo run --release -p supplier-id-check -- --eval                                                 # how many typing mistakes each check catches
cargo run --release -p supplier-id-check -- --samples 5000 | python3 supplier-id-check/compare.py  # 100,000 numbers judged by python-stdnum as well
cargo test -p supplier-id-check                                                                    # tests: no model, no network
```

## Measured

On 28 December 2026.

**Against an independent implementation.** `--samples 5000` writes 100,000 numbers, half valid and half with one
typing mistake, and [python-stdnum](https://github.com/arthurdejong/python-stdnum) 2.2 judged the same numbers: 99,914
verdicts agree. Of the other 86, 53 are Indian numbers from state 38 (Ladakh), which its list does not have, and 33
are Australian numbers starting with 10, which the published rule accepts. A first comparison on 10,000 numbers agreed
on 9,776 and showed three rules this demo had missed: Italian tax office codes, the second series of UK numbers and
the Dutch suffix 00.

**How many typing mistakes the check digits catch**, over 200 valid numbers of each kind with every digit changed and
every pair of neighbours swapped:

| Number                                                                         | One digit wrong | Neighbours swapped |
| ------------------------------------------------------------------------------ | --------------- | ------------------ |
| IBAN, LEI, France, Belgium, Poland, Switzerland, Australia, India, China, Vietnam | 100%         | 100%               |
| Brazil                                                                         | 100%            | 99.6%              |
| Italy                                                                          | 100%            | 98.3%              |
| Germany                                                                        | 100%            | 97.7%              |
| Product codes                                                                  | 100%            | 89.3%              |
| US routing number                                                              | 100%            | 88.9%              |
| Austria                                                                        | 100%            | 88.1%              |
| United Kingdom                                                                 | 98.8%           | 100%               |
| Portugal                                                                       | 98.4%           | 98.0%              |
| Japan                                                                          | 97.9%           | 98.4%              |
| Netherlands                                                                    | 82.2%           | 89.4%              |

## Limits

- A number that passes exists only in theory. Whether it is registered needs a lookup, for example in the EU's
  VIES service or the GLEIF database.
- The check digits of the Dutch VAT number miss one wrong digit in six, because the check accepts either of two
  methods; Austrian, US and product codes miss about one swap in nine.
- Tax numbers of other countries are added one by one; the open-source library python-stdnum covers many more.

The random numbers are generated; the examples come from public documentation of each scheme. The supplier is
invented.
