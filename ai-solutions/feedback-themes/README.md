# Themes in survey answers (AI solution 15)

"Anything else you'd like to tell us?" gets hundreds of answers that nobody reads past the first page. This demo
groups open answers into themes, names each theme with its most telling phrases, sizes it and quotes the most
typical answer. No language model, under a second for a thousand answers.

## How it works

1. **Terms.** Words without accents and without filler ("mình", "thấy", "nói chung"), plus pairs of words that
   stand next to each other in the answer, so "giao hàng" and "phí ship" count as phrases.
2. **Vectors.** TF-IDF: terms that are frequent in an answer but rare overall weigh most.
3. **Groups.** k-means makes 12 groups (more than we expect themes), best of four starts.
4. **Merge.** Groups whose centres are similar (cosine ≥ 0.2) are merged, repeatedly, so the number of themes
   comes from the answers. We tried the silhouette score to pick the number instead; on short answers it kept
   rising with more groups and picked the maximum every time.
5. **Name and example.** Up to three heaviest terms, phrases first, written with accents as most answers wrote
   them; the example is the answer nearest the theme's centre.

## What the code guarantees (tests in `src/lib.rs`)

- Filler words are dropped and pairs never cross a comma or a dropped word.
- On 240 generated answers from six themes, five to eight themes are found with at least 85% purity.
- Every theme has a name and an example answer that belongs to it.

## Run it

```sh
cargo run --release -p feedback-themes                  # 600 generated answers
cargo run --release -p feedback-themes -- --answers 150
cargo run --release -p feedback-themes -- --groups 20   # start with more groups
cargo test -p feedback-themes
```

## Measured

On 24 December 2026, answers generated from six themes (subjects × remarks, a fifth typed without accents):

| Answers | Themes found | Purity |
| ------: | -----------: | -----: |
|     150 |            7 |  83.3% |
|     300 |            7 |  93.3% |
|     600 |            6 |  96.0% |
|   1,200 |            6 |  86.7% |

Purity is the share of answers sitting in a theme whose majority shares their true theme. The merge threshold
(0.2) was chosen on these generated answers; on real answers, look at the themes and adjust it, or start with
more groups.

## Limits

- Themes are word-based: "giao chậm" and "đợi mãi mới nhận" end up together only if other answers link them.
  Embeddings (bge-m3 through Ollama, or fastembed) group by meaning and drop into the same pipeline.
- An answer with two topics lands in one theme.
- Names are terms, not sentences. A person renames themes in seconds; a model could too, from the examples.

Synthetic data only: all answers are generated.
