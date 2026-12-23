# Ask the sales database in Vietnamese (AI solution 7)

Managers want numbers ("doanh thu tháng 3", "khách nào chưa từng mua") without waiting for someone who knows
SQL. This demo turns the question into one SQL query, runs it on a read-only connection, and shows the SQL
next to the result, so anyone who reads SQL can check it.

## How it works

1. The model gets the table definitions, the allowed values of the coded columns (provinces, segments, order
   statuses) and a short glossary of business terms (revenue, order value, discounted sale). It returns
   `{sql, explanation, cannot_answer}`.
2. Code refuses the statement unless it is a single `SELECT` or `WITH … SELECT`, with no comments and none of
   `INSERT`, `UPDATE`, `DELETE`, `DROP`, `ATTACH`, `PRAGMA` and similar words outside string literals.
3. SQLite prepares it and must report it read-only. The connection is opened read-only with
   `PRAGMA query_only = ON` as a second lock. At most 200 rows come back.
4. If SQLite reports an error, the model sees the error once and may correct the query. A refused statement
   is not retried.

The sample database is synthetic and the same on every run: 48 customers in eight provinces, 15 products in
four categories, 600 orders in 2026.

## What the code guarantees (tests in `src/lib.rs`)

- `DELETE`, `UPDATE`, several statements, comments and data-changing CTEs never reach SQLite.
- Even a statement that slipped past the guard could not write: the connection refuses.
- Words inside quotes (`'update giá'`) are treated as data, not commands.
- A failing query gets exactly one correction; a refused one gets none.

## Run it

```sh
cargo run -p text-to-sql                     # three sample questions; needs a model, see ../README.md#models
cargo run -p text-to-sql -- --eval           # fourteen questions, compared with reference queries
cargo run -p text-to-sql -- "Doanh thu tháng 11 theo tỉnh?"
cargo test -p text-to-sql
```

`--eval` runs each reference query and compares results, not SQL text: rows in any order, extra columns
allowed, numbers within 0.5%.

## Measured

With qwen3:4b-instruct (Ollama) on 24 December 2026: **11 of 14** right (one after a correction), including
both questions that must be declined (deleting cancelled orders; gross profit, which needs cost data the
tables do not have). The three misses were declined or failed to run, so no wrong number was shown: the model
declined "khách hàng nào chưa từng đặt hàng" and the discounted-sale question, and averaged order lines
instead of orders.

The first run scored 6 of 14: the model declined questions because it could not see the rows. We told it the
query runs on live data, added the glossary, and changed one reference query to return only the product names
the question asks for. These questions were used while building, so they are not a held-out test. A larger
model should do better; try it with `CZAI_BACKEND=claude`.

## Limits

- Read-only does not mean harmless: a heavy query can still be slow on a big database. Use a replica and a
  statement timeout in production.
- The model can write a valid query that answers a different question. Showing the SQL and the explanation is
  the check; numbers that matter should be confirmed by someone who reads SQL.
- Column-level permissions (who may see salaries) belong in database views, not in the prompt.

Synthetic data only: customers, products and orders are generated.
