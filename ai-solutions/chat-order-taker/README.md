# Chat order taker (AI solution 1)

Customers order by chat: "cho chị 2 thùng nước suối với 1 thùng bia nhé". Someone has to read each message,
find the products, convert "10 kg đường" into packs, price the order and ask about anything unclear. This demo
does that, and a product the model invents can never reach the order.

## How it works

1. A language model reads the message and returns JSON: is it an order, and which products, quantities and
   units the customer wrote, word for word.
2. Code finds each product in the catalogue (`data/catalog.json`) by its folded words, so messages typed
   without accents match ("nuoc suoi" → Nước suối 500ml).
3. Code converts units with the catalogue's sizes (48 lon → 2 thùng; 15 kg gạo → 3 bao of 5 kg).
4. Code prices the lines and writes the reply. Anything unclear becomes a question instead of a line.

## What the code guarantees (tests in `src/lib.rs`)

- A product not in the catalogue becomes a question, never an order line.
- Words that fit several products ("2 thùng nước") lead to a question listing them.
- Units that do not divide ("7 kg gạo" when gạo comes in 5 kg bags) lead to a question.
- A one-letter typo never beats a real word ("trứng" does not match "đường trắng").
- Quantities of zero or above 1,000 are refused.
- Model output that does not match the schema is rejected before anything is built.
- Amounts and the total are computed by code.

## Run it

```sh
cargo run -p chat-order-taker -- "cho chị 2 thùng nước suối với 1 thùng bia"
cargo run -p chat-order-taker -- --eval --verbose   # the 16 sample messages
cargo test -p chat-order-taker                      # offline, no model needed
```

The run needs a model; see [the workspace README](../README.md#models).

## Measured

On 24 December 2026, `--eval` handled **15 of 16** sample messages as expected with qwen3:4b-instruct through
Ollama on an Apple M2 (about 2.5 s per message). The failure: the model wrote "ký" as the product in "3 ký".
The messages were written by us and used while building the demo, so they are not a held-out test.
We could not measure Claude here: no API key on the build machine.

## Limits

- One message at a time; no memory of earlier messages ("thêm 1 thùng nữa" needs the previous order).
- The catalogue is small. A real shop would search a product database and use embeddings for fuzzy names.
- Delivery times ("giao chiều mai") are not read yet.

Synthetic data only: the products, prices and messages are invented.
