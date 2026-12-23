# Marketplace listings from a spec sheet (AI solution 19)

A shop with 500 products needs 500 listings on Shopee, Lazada and its own site, each with a searchable title and
the right numbers. A language model writes them in seconds, but one wrong number is a return, and one "tốt nhất"
can get the listing removed. This demo writes the listing and checks it before anyone publishes it.

## How it works

1. The model gets the spec sheet (brand, type, specs, warranty, what is in the box, keywords) and writes a title
   of at most 120 characters, 3 to 5 bullet points and a short description.
2. Code checks:
   - the title is at most 120 characters and contains the brand and the keywords;
   - every number in the copy is on the spec sheet ("4–6 người" is flagged even if plausible);
   - the warranty is stated with its number of months;
   - no superlatives ("nhất", "số 1", "hàng đầu"), absolute claims ("100%", "tuyệt đối") or health claims
     ("kháng khuẩn", "diệt virus", "chữa"). Vietnam's Advertising Law (2012, Article 8) bans "nhất", "tốt nhất",
     "số một" and similar words without legal proof.
3. A clean listing goes to a person for review; a flagged one lists what to fix.

## What the code guarantees (tests in `src/lib.rs`)

- A listing built from the sheet passes, except for numbers not on the sheet.
- "tốt nhất, diệt virus 100%" raises a superlative, a medical claim and an absolute claim.
- Titles over 120 characters and listings without the warranty are flagged.

## Run it

```sh
cargo run -p listing-writer              # the air fryer; needs a model, see ../README.md#models
cargo run -p listing-writer -- --eval    # all three products
cargo test -p listing-writer
```

## Measured

With qwen3:4b-instruct (Ollama) on 24 December 2026, first run, no changes made after it: **0 of 3** listings
passed, and every flag was a real problem.

- The model garbled numbers it was copying: "80–200 °C" became "80–20 0°C", "750 ml" became "75-0 ml", and one
  description stopped at "24–5". The number check caught all three.
- None of the three stated the warranty, although the instructions asked for it.
- Titles, keywords and the banned-word rules all passed: no superlatives or health claims.

This is the case for checking generated copy rather than trusting it. A larger model (`CZAI_BACKEND=claude`)
makes fewer such slips; the checks stay.

## Limits

- The banned list is a starting point, not legal advice; marketplaces add their own rules (no phone numbers, no
  links to other shops).
- Checks cannot judge whether the copy sells. A/B test titles on the marketplace.
- Images matter more than text on marketplaces; this demo does not touch them.

Synthetic data only: brands and products are invented.
