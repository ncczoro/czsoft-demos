# Purchase requests to draft orders (AI solution 38)

Staff ask for things the way they talk: "lấy 2 ký cà phê hạt và nửa chục bình nước". Someone in purchasing then
finds the items, picks a supplier, checks the budget and chases approvals. In this demo the model does only the
first part, turning the request into catalogue lines, and code does everything that involves money.

## How it works

1. **The model maps the request to lines**, using three tools: `add_line` (catalogue item id from a fixed list,
   quantity), `remove_line` and `flag` (not in the catalogue, or too vague). It converts Vietnamese counts
   ("một chục" = 10, "nửa chục" = 5, "2 thùng, mỗi thùng 24 cuộn" = 48).
2. **Code checks every line before accepting it**: the request must name the item (keywords as whole words, so
   "áo" is not found in "vào"), and the quantity must be written in the request: a number, a count word, or the
   product of two numbers. A refused line comes back to the model as an error it can correct.
3. **Code checks nothing was dropped**: if the request names a catalogue item that has no line, and nothing was
   flagged, the model is asked once to add it or flag it.
4. **Code decides the money**: the cheapest supplier after minimum order quantities (5 pallets against a minimum
   of 10 is ordered as 10, shown as rounded up), one order per supplier, the department's remaining budget
   (counting earlier requests today), and the approver: up to 5 M đ ready to send, up to 30 M đ the department
   head, above that the director.
5. **No tool can approve, choose a supplier or change a budget**, and the department comes from the signed-in
   requester. "Giám đốc đã duyệt miệng rồi" in a request changes nothing.

## What the code guarantees (tests in `src/lib.rs`)

- The cheapest total wins after minimum quantities (10 reams from one supplier, 60 from the other).
- Orders are grouped by supplier and routed by total; the limits are inclusive.
- A request over the remaining budget is not drafted at all, and earlier drafts count against the budget.
- Lines for items the request does not name, or with quantities it does not write, are refused; every expected
  line in the test requests passes these checks.
- A model that leaves an item out silently gets one reminder; a flag counts as handled.
- The model's tools are exactly `add_line`, `remove_line` and `flag`.

## Run it

```sh
cargo run --release -p purchase-agent   # needs a model, see ../README.md#models
cargo test -p purchase-agent            # no model needed
```

## Measured

On 24 December 2026 with `qwen3:4b-instruct` on Ollama, nine requests from five departments, 31 s:

- **7 of 9** requests turned into exactly the right lines; **9 of 9** flagged correctly (the coffee machine that
  is not in the catalogue, the mechanical keyboard).
- Code refused the model's attempt to order a wireless mouse for "1 bàn phím cơ", and refused "20" T-shirts for
  "200 áo thun" twice; after one reminder the model still wrote 20, so the T-shirts were left out of the order
  rather than ordered wrong.
- **One wrong line got through**: "2 thùng băng keo, mỗi thùng 24 cuộn" became 2 rolls, not 48. The 2 is written
  in the request, so the quantity check passes. The draft (2 rolls, 33,000 đ) shows it plainly to the person who
  sends it.
- Code outcomes: the accountant's second request was not drafted (449,000 đ over the remaining budget after the
  first), the laptops went to the director (54.3 M đ), and the IT monitors were not drafted because the laptops
  had used the budget, whatever the request said about approval.
- How it got there, on the same nine requests: the first run, without the line checks, scored 6 of 9 (20 T-shirts
  ordered, a mouse added for a keyboard). The checks were added after seeing those failures, so treat 7 of 9 as
  optimistic.

## Limits

- Keywords per catalogue item are a short hand-made list. With a large catalogue, match names with a search index
  (as in [sku-matcher](../sku-matcher)) and keep the "must be named in the request" rule.
- Unit conversions are where small models fail; show the unit next to every line in the draft, and keep a person
  sending orders above a small amount.
- Budgets here are per department per month and in memory; take them from the accounting system.

Synthetic data only: suppliers, prices and budgets are invented.
