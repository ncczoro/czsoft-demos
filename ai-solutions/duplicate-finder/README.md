# Duplicate customer records (AI solution 8)

The same customer gets entered again and again: "Công ty TNHH Hưng Thịnh", "Cty Hung Thinh", "Hưng Thịnh" with
the phone written three ways. Reports double-count them and debts are split across records. This demo finds
the duplicates without a language model, and says why it thinks two records match.

## How it works

1. **Normalise.** Names lose accents and legal-form words ("Công ty TNHH", "Cty", "Anh", "Chị"); phones become
   ten digits starting with 0 (`+84 912 345 678` and `0912.345.678` are the same); e-mails are lowercased.
2. **Block.** Comparing every pair of 4,000 records is 9 million comparisons. Records are compared only if
   they share a phone, an e-mail or one band of a MinHash signature of their name (16 bands of 3), which
   finds names with most character trigrams in common. Blocks shared by more than 60 records, such as a very
   common shop name, are skipped; phones and e-mails still pair those records.
3. **Score.** Name similarity (trigram Jaccard or edit distance, whichever is higher), address word overlap,
   same phone, same e-mail, and a penalty for two different phones. Every score comes with its reasons.
4. **Decide.** 0.80 or more: merged. 0.55 to 0.80: a person checks. Merged pairs are joined into groups.

## What the code guarantees (tests in `src/lib.rs`)

- The same company typed as "Công ty TNHH Hưng Thịnh" and "Cty Hung Thinh" with the phone in two formats is
  merged, with "same phone" among the reasons.
- Two people both called "Nguyễn Văn An", with different phones and addresses, are not even sent for review.
- Blocking compares less than 5% of all pairs on 1,000 generated customers.
- On generated data, automatic merges are at least 97% precise and find at least 70% of true duplicates.

## Run it

```sh
cargo run --release -p duplicate-finder                   # 3,000 customers, examples of merges and reviews
cargo run --release -p duplicate-finder -- --eval         # precision and recall over five generated sets
cargo run --release -p duplicate-finder -- --customers 20000
cargo test -p duplicate-finder
```

## Measured

On 24 December 2026, 3,000 generated customers (about 4,300 records, 30% entered again one or two times with
missing accents, typos, short names like "Anh Giang", other phone formats or no phone):

- 96,428 pairs compared instead of 9.4 million (1.0%), in 0.3 seconds on an Apple M2.
- Over five generated sets: **100% precision** on automatic merges, **73.5–76.8% recall**, and 292–368 pairs
  sent to a person per set.

Generated data is cleaner than a real customer list: the variations are the ones we wrote, so the precision
here is an upper bound. On real data, start with a higher merge threshold and lower it as reviews confirm.

## Limits

- Never merge records automatically in a live system without keeping both originals and a way to undo.
- Family members sharing a phone at one address can look like one customer; the review band is for them.
- For millions of records, the same blocking idea works in a database (or with a library such as Splink).

Synthetic data only: names, phones (`09xxxxxxxx`), e-mails (`@example.vn`) and addresses are generated.
