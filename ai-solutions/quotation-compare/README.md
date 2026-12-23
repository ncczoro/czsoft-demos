# Quotation comparison (AI solution 4)

Three suppliers answer the same request in three styles: one quotes per box of five reams, one includes VAT,
one leaves an item out and charges delivery. Comparing them means rewriting every price on the same basis by
hand. This demo reads the quotes, puts them on one basis and ranks the complete ones.

## How it works

1. A language model reads each quote into fields: for each requested item, the price **as written** and the
   unit words after it, copied exactly ("thùng (5 ram)", "hộp 20 cây"); whether VAT is included and at what
   rate; the delivery fee.
2. Code checks that every number and unit the model reports is written in the quote.
3. Code decides the pack size from the copied unit words: "thùng (5 ram)" is 5 reams, "hộp 20 cây" is one box.
4. Code converts every price to the requested unit before VAT, then adds VAT and delivery.
5. Complete quotes are ranked by total; an incomplete quote is shown but never wins on price.

## Why code decides the pack size

In our first run the local model read "65.000đ/hộp 20 cây" as 20 units per price, making one supplier look 20
times cheaper for pens and winning the comparison. The number 20 was in the quote, so a number check alone did
not catch it. Now the model only copies words and code does the arithmetic; a unit it cannot interpret ("thùng"
with no size) goes to a person.

## What the code guarantees (tests in `src/lib.rs`)

- A price, VAT rate, fee or unit not written in the quote is rejected.
- "thùng (5 ram)" becomes 5 reams; "hộp 20 cây" stays one box; an unsized box needs a person.
- VAT-inclusive prices are converted before comparing.
- An incomplete quote never ranks above a complete one.

## Run it

```sh
cargo run -p quotation-compare   # needs a model; see ../README.md#models
cargo test -p quotation-compare
```

## Measured

With qwen3:4b-instruct (Ollama) on 24 December 2026 the three sample quotes ranked as computed by hand: Hoa Mai
53,436,000 đồng, Giấy Việt 54,378,000 đồng, Thành Đạt incomplete.

## Limits

- Prices are compared on price alone; delivery time, payment terms and quality need a person's weighting.
- Units are matched by the request's unit word; synonyms ("cuốn" for "ram") would need a small table.

Synthetic data only: suppliers are invented and marked "DỮ LIỆU MẪU".
