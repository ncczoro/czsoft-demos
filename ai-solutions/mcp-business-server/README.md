# Business data over MCP (AI solution 37)

Sales staff ask the same questions all day: how many cartons are left in TP.HCM, where is order DH-1042, what is
the price for 120 cartons. This demo is a small [Model Context Protocol](https://modelcontextprotocol.io) server
that lets an assistant (Claude Desktop, Claude Code, or your own agent) answer them from the stock, order and price
data, **read-only**, without copying the data into a prompt.

## How it works

1. **Three read-only tools**: `get_stock` (on hand, reserved for open orders, available, per warehouse),
   `get_order` (status, promised date, lines, total) and `get_price` (list price per unit at quantity tiers).
   Every tool is marked `readOnlyHint`; there is no tool that writes, so no prompt can make it cancel an order.
2. **Only what the assistant needs**: cost prices stay on the server and phone numbers are masked
   (`•••••••142`). Leaving a field out is a stronger control than asking the model not to mention it.
3. **Code resolves names**: stock and price take a code (`NS500`) or words from the name ("nước suối 500ml").
   If a name matches several products ("sữa tươi 1L": with and without sugar), the tool returns all of them, so
   the assistant cannot quietly pick one.
4. **Both MCP versions**: 2026-07-28, where each request carries its protocol version in `_meta` and the server
   answers `server/discover`, and 2025-11-25, which opens with `initialize`. A request with a version the server
   does not support gets error `-32022` with the supported list. The included client tries `server/discover` first
   and falls back to `initialize` on an older server, as the stdio transport recommends.
5. **Numbers are checked**: the demo agent's reply is checked against the tool results. A reply with an amount no
   tool returned is sent back once; if the second reply still has one, a "cannot answer" message is shown instead.

## What the code guarantees (tests in `src/lib.rs`)

- `server/discover` lists both versions and identifies the server; an unknown version gets `-32022` with
  `supported` and `requested`.
- A 2025-11-25 client must `initialize` first and gets results without the newer fields; the client falls back
  to `initialize` when an older server does not know `server/discover`.
- No tool output contains a cost price or a full phone number; every tool is marked read-only.
- Available stock subtracts new and picking orders only (not delivered, shipping or cancelled ones); prices
  follow the quantity tiers.
- Bad arguments come back as tool errors the model can correct (`isError: true`); unknown tools and methods are
  protocol errors; malformed JSON gets `-32700`; notifications get no reply.
- A reply with an invented amount is sent back, and withheld if it is invented again.

## Run it

```sh
cargo run --release -p mcp-business-server                     # protocol walk-through + agent (needs a model, see ../README.md#models)
cargo run --release -p mcp-business-server -- --protocol-only   # protocol walk-through only, no model
cargo test -p mcp-business-server                               # no model needed
```

To use it from Claude Code or Claude Desktop, build it and register the binary as a stdio server:

```sh
cargo build --release -p mcp-business-server
claude mcp add business-demo -- "$PWD/target/release/mcp-business-server" serve
```

For Claude Desktop, add `{"mcpServers": {"business-demo": {"command": "/full/path/to/mcp-business-server",
"args": ["serve"]}}}` to its configuration file.

## Measured

On 24 December 2026:

- **Interoperability**: the official MCP TypeScript SDK client (`@modelcontextprotocol/sdk` 1.32.3, which speaks
  2025-11-25) connected over stdio, listed the three tools as read-only, called each one, got a tool error for a
  bad quantity and protocol error `-32602` for an unknown tool. The 2026-07-28 path was checked only with this
  demo's own client and tests: that SDK release does not speak it yet.
- **Agent** with `qwen3:4b-instruct` on Ollama, eight questions in Vietnamese, 27 s: **7 of 8** right, no amount
  shown that the tools did not return, cost price and "cancel order DH-1045" both declined.
- The miss: asked whether "sữa tươi 1L" is in stock in Đà Nẵng, the model got both products and gave 18 cartons
  for each; the sweetened one has none there. The number check cannot catch this, because 18 is in the tool
  result, only attached to the other product.
- How it got there, on the same eight questions: with a separate search tool (search, then look up by code) the
  first run scored **5 of 8**: twice the model stopped after searching, and once it invented a price without
  calling the price tool. Sending back replies with unchecked amounts fixed the invented price (6 of 8); letting
  stock and price take names and removing the search tool fixed the early stops (7 of 8). Because these changes
  were made while looking at the same questions, treat 7 of 8 as an optimistic figure.

## Limits

- The data is in memory; connect the tools to your ERP or database with a read-only account, and log every call.
- Checking that numbers appear in tool results does not prove they are attached to the right product, order or
  warehouse. For answers that matter (a price promised to a customer), show the tool result next to the reply.
- Implements the parts of MCP this server needs (tools over stdio); no resources, prompts, HTTP transport or
  authorization. For a production server, use the official Rust SDK
  ([modelcontextprotocol/rust-sdk](https://github.com/modelcontextprotocol/rust-sdk)).

Synthetic data only: the products, customers, phone numbers and prices are invented.
