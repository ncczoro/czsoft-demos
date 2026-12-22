# Results: holdout

23 queries, 94 products. Embedding model: bge-m3. Run 2026-12-22.

A query is **found** when a product it expects is in the top 5, and **first** when one is ranked first.

| Method | Found in top 5 | Ranked first |
| --- | --- | --- |
| Name contains the query | 1/23 (4%) | 1/23 (4%) |
| Keyword (no accents, typos) | 21/23 (91%) | 18/23 (78%) |
| Meaning only (bge-m3) | 23/23 (100%) | 19/23 (83%) |
| Keyword + meaning | 23/23 (100%) | 21/23 (91%) |

## Found in top 5, by kind of query

| Kind | Queries | Name contains the query | Keyword (no accents, typos) | Meaning only (bge-m3) | Keyword + meaning |
| --- | --- | --- | --- | --- | --- |
| Typed with accents | 2 | 0 | 2 | 2 | 2 |
| Without accents | 4 | 1 | 4 | 4 | 4 |
| With a typo | 3 | 0 | 3 | 3 | 3 |
| Short forms (ko, k, dt) | 2 | 0 | 2 | 2 | 2 |
| Regional or other words | 3 | 0 | 3 | 3 | 3 |
| Describes a need | 6 | 0 | 6 | 6 | 6 |
| In English | 3 | 0 | 1 | 3 | 3 |

Median time per query on this machine: keyword 0.39 ms; keyword + meaning 26 ms (most of it is embedding the query).

## Misses of keyword + meaning

None.
