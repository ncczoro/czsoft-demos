# Customs code finder (AI solution 68)

Every product that crosses a border needs a customs code. The first six digits are the same worldwide, and a
wrong one means the wrong duty, a delay or a fine. Online shops that start selling abroad have thousands of
products described in marketing words, and a broker charges per line.

## How it works

1. Search over the descriptions of 125 four-digit headings proposes the eight closest ones.
2. A language model picks one of the eight, or none, and copies the words of the product description that
   decided it.
3. Code checks that the quote is really in the description.
4. The same question is asked again with the list turned around, because small models favour what comes first.
   Only an answer that stays the same is suggested.
5. Everything else goes to a customs broker with the reason, for example that two headings both seem to fit.

## What the code guarantees (tests in `src/lib.rs`)

- The model can only choose a heading from the list search gave it. An invented code is refused.
- A reason that is not in the product description sends the product to a person.
- Two different answers to the same question are never turned into a suggestion.

## Run it

```sh
cargo run --release -p hs-code-finder                                        # needs Claude or a local model
cargo run --release -p hs-code-finder -- "Bamboo cutting board, 40 x 30 cm"  # your own product
cargo run --release -p hs-code-finder -- --eval                              # 50 products with known headings
cargo test -p hs-code-finder                                                 # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with the local model qwen3:4b-instruct. The first 24 products were used while building the demo; the
other 26 were written afterwards and run once.

| Products       | Number | Heading in the top 8 | Search alone right | Model asked once right | Suggested, right | To the broker |
| -------------- | ------ | -------------------- | ------------------ | ---------------------- | ---------------- | ------------- |
| while building | 24     | 22                   | 16                 | 22                     | 21 of 21         | 3             |
| unseen         | 26     | 25                   | 23                 | 24                     | 23 of 23         | 3             |

The six products sent to the broker: building blocks and a toothbrush, whose heading search had not proposed; a football,
which shares no word with "balls"; a leather wallet and an HDMI cable, for which two headings seemed to fit; and a USB
flash drive, because the model misspelt its own quote.

An earlier version asked for a "quote" and the model copied the text of the heading instead of the product. Naming the
field `product_words` fixed it.

## Limits

- It knows 125 common headings out of more than 1,200, described in our own words. The legal texts and notes
  decide in real cases.
- Four digits are a start: a declaration needs six for the world and eight to ten for the country.
- The test products are ordinary retail goods. Machine parts, sets and chemicals are much harder.
- Binding decisions come only from customs authorities; ask for an advance ruling when a lot of money depends on
  it.

The products are invented. Heading numbers follow the Harmonized System; their descriptions are our own words.
