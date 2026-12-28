# Search across languages (AI solution 98)

A customer in São Paulo asks why the parcel does not move, and the answer has stood in the English help pages
for years. A search by words finds nothing, because no word is the same. Translating every page into every
language costs money each time something changes, and translating every question sends it to somebody else's
server.

## How it works

1. Articles are cut into passages of up to three sentences, each with its title in front.
2. An embedding model turns every passage into a point. Texts with the same meaning lie close together, whatever
   the language.
3. A question becomes a point as well; the nearest passage shows the article.
4. If even the nearest one is too far away, there is no answer, and a person gets the question.

## What the code guarantees (tests in `src/lib.rs`)

- The reply is always a passage from your own pages. The model writes nothing.
- Questions never leave the computer: the model runs locally and needs about 1.2 GB.
- Every hit carries its distance, so the limit can be set with your own questions.

## Run it

```sh
cargo run --release -p multilingual-search                              # eight questions
cargo run --release -p multilingual-search -- "¿Puedo pagar a plazos?"  # your own question
cargo run --release -p multilingual-search -- --eval                    # 32 questions in eight languages
cargo run --release -p multilingual-search -- --check xquad/            # public questions, translated by people
cargo test -p multilingual-search                                       # tests: no model, no network
```

Model setup: [the workspace README](../README.md#models).

## Measured

On 28 December 2026 with bge-m3 on a laptop. XQuAD holds 240 paragraphs of English Wikipedia with questions that
people have translated. For each language 120 questions, spread over the whole set, had to find their paragraph again;
the paragraphs were stored as 492 passages, which took 20 seconds:

| Questions in         | Right one first | Among the first three | By words: first |
| -------------------- | --------------- | --------------------- | --------------- |
| English              | 95.8%           | 100.0%                | 90.8%           |
| Spanish              | 95.0%           | 100.0%                | 20.0%           |
| German               | 93.3%           | 98.3%                 | 34.2%           |
| Russian              | 91.7%           | 98.3%                 | 8.3%            |
| Hindi                | 91.7%           | 96.7%                 | 5.8%            |
| Turkish              | 90.8%           | 96.7%                 | 36.7%           |
| Arabic               | 89.2%           | 95.8%                 | 3.3%            |
| Chinese              | 89.2%           | 99.2%                 | 2.5%            |
| Vietnamese           | 87.5%           | 97.5%                 | 30.0%           |
| Thai                 | 87.5%           | 97.5%                 | 9.2%            |
| **all but English**  | **90.6%**       | **97.8%**             | **16.7%**       |

"By words" is BM25, the ranking most search engines use. It still finds a few, thanks to names and numbers.

The 32 invented questions about a bicycle shop: 22 of 24 led to the right article (1 of 24 by words), and all 8 questions
without an article got no answer. The two misses: somebody who does not like the helmet was sent to the article about
stolen bicycles, and a mistyped street scored 0.49, just below the limit of 0.52, and went to a person.

## Limits

- It finds the page; the customer still has to read English, or a person or model translates that one passage.
- The limit for "no answer" was chosen with 32 invented questions. Yours needs its own.
- Names, article numbers and codes are better found by words. A product should use both.

Synthetic data only: every company, person and number here is invented.
