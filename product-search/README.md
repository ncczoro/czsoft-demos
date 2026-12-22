# Product search · Tìm sản phẩm không dấu

Shop search that finds products when customers type without accents ("noi chien khong dau"), make typos, use
regional words ("bàn ủi" for "bàn là") or describe what they need ("đồ dùng khi mất điện"). The page runs every query
three ways side by side, so the difference is visible. The meaning model runs on your own computer through
[Ollama](https://ollama.com).

Ô tìm kiếm cho cửa hàng, tìm đúng sản phẩm khi khách gõ không dấu, gõ sai, dùng từ địa phương hoặc tả nhu cầu bằng lời
của họ. Trang chạy mỗi truy vấn theo ba cách cạnh nhau để thấy rõ khác biệt. Mô hình ngữ nghĩa chạy ngay trên máy qua
Ollama.

## Why

Many Vietnamese customers search without accents, especially on a computer keyboard, and many shop searches match only
the exact string. A customer who types "may hut bui" sees "no results" and leaves, although the shop sells three
vacuum cleaners. Fixing accents is cheap; understanding "đồ dùng khi mất điện" needs a model. This demo measures how
much each step adds.

## Run it

Node 24 or later and [Ollama](https://ollama.com/download) with about 1.2 GB of disk space for the model.

```sh
ollama pull bge-m3   # 1.2 GB
npm install
npm run index        # embeds the 94 products into data/vectors.json
npm start            # http://127.0.0.1:4504
npm test             # 13 tests; they do not need Ollama
npm run eval         # scores eval/queries.json, writes eval/results-queries.md
```

Without Ollama or without the index, the page still works and says that it is searching by keyword only. Change the
model with `EMBED_MODEL` and the server with `OLLAMA_HOST`; then run `npm run index` again (the server refuses an index
built with another model).

## How it works

1. **Usual search** (the baseline): the product name contains the query, ignoring case. This is what
   `name LIKE '%query%'` gives in SQLite or PostgreSQL.
2. **Keyword search** with [MiniSearch](https://github.com/lucaong/minisearch) (BM25). Each word is indexed twice, as
   written and without accents, so "noi chien" matches "Nồi chiên" while a query typed with accents still ranks exact
   words higher. Words of 3 letters or more match as prefixes; words of 4 or more allow small typos. Text is normalised
   to one Unicode form first, so text pasted from a Mac matches text typed on Windows. "Khoẻ" and "khỏe", the old and
   new tone placements, match too.
3. **Meaning search** with [bge-m3](https://huggingface.co/BAAI/bge-m3). `npm run index` turns each product's name,
   category and description into a vector, twice: as written and without accents. The model places "may hut bui" far
   from "máy hút bụi", so a product scores the better of the two. The query is embedded when it is searched (about 25
   ms here) and cached.
4. **Fusion.** The top 20 from keyword and meaning search are merged by reciprocal rank fusion: each list gives a
   product 1 / (60 + rank). Ranks, unlike BM25 and cosine scores, are comparable, so there are no weights to tune.
   Each result shows which method found it.

## The catalog

`src/catalog.ts` holds 94 invented products of "CỬA HÀNG GIA DỤNG MẪU F (DỮ LIỆU MẪU)" in eight categories: kitchen,
fans and heating, cleaning, phone accessories, audio, lighting, health and beauty, smart home. Names, prices and
descriptions are made up; no brands. Product names are Vietnamese in both languages of the page.

## Measured

Apple M2 with 16 GB of memory, Ollama 0.40.25, Node 24.24.0, 23 December 2026 (UTC). A query counts as **found** when
a product it expects is in the top 5, and **first** when one is ranked first.

| Query set | Usual search | Keyword | Meaning only | Keyword + meaning |
| --- | --- | --- | --- | --- |
| `eval/queries.json`, 42 queries: found | 4 (10%) | 38 (90%) | 39 (93%) | 39 (93%) |
| ... ranked first | 4 | 37 | 36 | 38 (90%) |
| `eval/holdout.json`, 23 queries: found | 1 (4%) | 21 (91%) | 23 (100%) | 23 (100%) |
| ... ranked first | 1 | 18 | 19 | 21 (91%) |

- **Both sets were written before any search code** (see the commit history). The first was used for tuning; the
  held-out set was run once, with no changes after it. Per-kind tables and every miss are in
  `eval/results-queries.md` and `eval/results-holdout.md`.
- **Tuning was one change.** The first run had meaning-only search ranking the right product first for 26 of 42
  queries, because unaccented queries landed far from accented products. Adding unaccented product vectors raised that
  to 36. Keyword + meaning went from 40 found and 36 first to 39 found and 38 first. Halving the weight of meaning
  search in the fusion changed nothing, so it stayed equal.
- **Usual search** finds products only when the customer types part of the name exactly, with accents. Of the 59
  queries not typed that way, it found 2, both names with no accented letters ("camera an ninh", "loa bluetooth").
- **Where meaning helps:** English ("hair dryer", "blood pressure monitor", "robot vacuum") and needs such as "trông
  nhà khi đi vắng". Keyword search found 1 of 7 English queries; keyword + meaning found 5.
- **Speed:** keyword search takes under half a millisecond per query (median 0.21 to 0.39 ms); keyword + meaning a
  median of 23 to 26 ms, almost all of it embedding the query. Indexing 94 products twice took 5.8 seconds; the index
  is 2.4 MB.
- **Nothing leaves the machine.** The page talks only to its own server (Chrome's network log); the server talks only
  to Ollama on `127.0.0.1` (`lsof`).

## Limits

- **The same person wrote the catalog and the queries.** Descriptions share words with some "need" queries, which
  flatters keyword search. Real catalogs often have thin descriptions, where meaning search matters more. A real
  deployment should take its queries from the shop's search log, including the searches that found nothing.
- Still missed: "air fryer" and "power bank" (the catalog has only Vietnamese names; adding English names or
  synonyms to each product is the fix), and "may say tóc": keyword search ranked the hair dryer first, but fusion pushed it out of the top 5,
  because products found by both methods, even lower down, outscore one found first by only one.
- The baseline is deliberately the common case. A MySQL database with an accent-insensitive collation would find
  unaccented queries, but not typos, regional words or needs.
- 94 products fit in memory. Tens of thousands need a real search engine (Meilisearch, Typesense, or PostgreSQL with
  `unaccent` and pgvector) and re-indexing when products change.
- No filters, sorting, stock or prices in ranking. The server listens only on `127.0.0.1` and is not hardened for the
  internet.

## Stack

TypeScript run directly by Node 24, `node:http`, `node:test`, [MiniSearch](https://github.com/lucaong/minisearch) 7
(MIT, no dependencies), Ollama with bge-m3 (MIT). Plain JavaScript and CSS in the browser, no build step.
