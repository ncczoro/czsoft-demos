# Results: queries

42 queries, 94 products. Embedding model: bge-m3. Run 2026-12-22.

A query is **found** when a product it expects is in the top 5, and **first** when one is ranked first.

| Method | Found in top 5 | Ranked first |
| --- | --- | --- |
| Name contains the query | 4/42 (10%) | 4/42 (10%) |
| Keyword (no accents, typos) | 38/42 (90%) | 37/42 (88%) |
| Meaning only (bge-m3) | 39/42 (93%) | 36/42 (86%) |
| Keyword + meaning | 39/42 (93%) | 38/42 (90%) |

## Found in top 5, by kind of query

| Kind | Queries | Name contains the query | Keyword (no accents, typos) | Meaning only (bge-m3) | Keyword + meaning |
| --- | --- | --- | --- | --- | --- |
| Typed with accents | 4 | 3 | 4 | 4 | 4 |
| Without accents | 10 | 1 | 10 | 9 | 9 |
| With a typo | 6 | 0 | 6 | 6 | 6 |
| Short forms (ko, k, dt) | 4 | 0 | 4 | 4 | 4 |
| Regional or other words | 6 | 0 | 6 | 6 | 6 |
| Describes a need | 8 | 0 | 8 | 7 | 8 |
| In English | 4 | 0 | 0 | 3 | 2 |

Median time per query on this machine: keyword 0.21 ms; keyword + meaning 23 ms (most of it is embedding the query).

## Misses of keyword + meaning

- "may say tóc" expected may-say-toc; got may-uon-toc, tiet-trung-binh-sua, may-tam-nuoc, may-do-duong-huyet, may-xong-mat
- "air fryer" expected noi-chien-5l, noi-chien-3l; got lo-vi-song, luu-dien-modem, am-sieu-toc, tao-am, bep-hong-ngoai-doi
- "power bank" expected sac-du-phong-10k, sac-du-phong-20k; got quat-tich-dien, may-cao-rau, lo-nuong, cu-sac-65w, ban-la-kho
