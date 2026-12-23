# Supplier product matcher (AI solution 25)

Every supplier writes product names their own way: "ST KĐ 180ML L4", "SUA TUOI KHONG DUONG 180ml x4" and
"Sữa tươi không đường 180ml (lốc 4)" are the same item, while "Sữa tươi không đường 1L" is not. Matching price
lists and delivery notes to your catalogue by hand takes hours, and a wrong match puts a single bottle's price on
a case of 24. This demo matches names automatically when it is sure and sends the rest to a person. No language
model.

## How it works

1. **Sizes and packs are read, not guessed**: "500ml", "0,5L", "0.5 lit", "1000g", "1 kg", "lốc 4", "L4", "x24",
   "thùng 24", "T30". A catalogue item with a different size or pack is never a candidate, however similar its
   name. Manufacture and expiry dates ("NSX 2026", "HSD 12/2027") are ignored.
2. **Names are compared** by character trigrams (TF-IDF, cosine) after removing accents and expanding trade
   abbreviations (ST = sữa tươi, KĐ = không đường, NS = nước suối …), so case, accents and small typos matter
   little.
3. **Automatic match** only when all of these hold: the best score is at least 0.55, it beats the second by
   0.08, every word of the catalogue name appears in the supplier's name (one dropped letter forgiven in longer
   words), and the line has no number the code could not read. "Sữa tươi 1L" fits both "có đường" and "không
   đường", so a person picks; "NƯỚC SUỐI 500ML thùg 24" has a number that might be a pack size, so a person
   checks.
4. **Otherwise** a person sees the top three candidates, or the line is marked as not in the catalogue when
   nothing scores 0.3.

## What the code guarantees (tests in `src/lib.rs`)

- Sizes are read the same in every notation; a line with an unread number is flagged.
- A different size is never matched; a name that fits two products goes to a person.
- On 400 generated supplier lines, no automatic match is wrong.

## Run it

```sh
cargo run -p sku-matcher                          # 1,000 generated supplier lines
cargo run -p sku-matcher -- --seed 3              # another set
cargo run -p sku-matcher -- "ST KĐ 180ML L4"      # one line
cargo test -p sku-matcher
```

## Measured

On 24 December 2026, 1,000 generated supplier lines against a 35-item catalogue, four seeds (2026, 1, 2, 3). The
generator changes case, removes accents, swaps size and pack notation and uses abbreviations; it also adds things
the matcher was not written for: extra words ("hàng mới", "loại 1", "NSX 2026"), a dropped word, two words run
together, a dropped letter.

| Seed | Lines for stocked products | Matched automatically | Wrong | To a person (right product first) | Called not stocked |
| ---- | -------------------------- | --------------------- | ----- | --------------------------------- | ------------------ |
| 2026 | 899                        | 805 (89.5%)           | 0     | 92 (82)                           | 2                  |
| 1    | 908                        | 807 (88.9%)           | 0     | 100 (88)                          | 1                  |
| 2    | 898                        | 792 (88.2%)           | 0     | 102 (93)                          | 4                  |
| 3    | 907                        | 824 (90.9%)           | 0     | 83 (76)                           | 0                  |

Lines for products not in the catalogue (92–102 per seed): 76–88 marked not stocked, the rest sent to a person
(usually "Sữa chua uống 180ml (lốc 4)" offered as "Sữa tươi … 180ml (lốc 4)"), none matched automatically.

The first version matched "Sữa tươi 1L" to "có đường" on name similarity alone, and matched "NƯỚC SUỐI 500ML thùg
24" (a case, with a typo) to the single bottle. The word-coverage and unread-number rules were added for those two
cases, and the generator was made harder after the first runs came out at 100%. These figures come from data
written by the same author as the matcher; expect lower numbers on your suppliers' real lists.

## Limits

- Abbreviations are a short hand-written list; each supplier adds their own. Store the person's decisions and
  learn new abbreviations and aliases from them.
- Brands, flavours and grades ("loại 1" vs "loại 2") need their own fields in the catalogue to be checked like
  sizes.
- A large catalogue (10,000+ items) needs blocking (by size and first word) before scoring; the rules stay the
  same.

Synthetic data only: the catalogue and supplier lines are invented.
