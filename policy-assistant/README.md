# Policy assistant · Hỏi sổ tay công ty

Ask a company handbook a question in Vietnamese or English. The answer cites the handbook section it comes from,
and says so when the handbook does not cover the question. Both models run on your own computer through
[Ollama](https://ollama.com): no question or document leaves the machine.

Hỏi sổ tay nhân viên bằng tiếng Việt hoặc tiếng Anh. Câu trả lời ghi rõ mục nào trong sổ tay làm nguồn, và nói thẳng
khi sổ tay không đề cập. Cả hai mô hình chạy ngay trên máy của bạn qua Ollama: không câu hỏi hay tài liệu nào rời khỏi
máy.

## Why

Staff ask the same policy questions again and again, and the answers sit in long documents. A chatbot that guesses
is worse than none. This demo shows the pattern CZsoft uses: answer only from retrieved passages, cite each one,
refuse when nothing fits, and measure all three on questions written in advance. Running the models locally keeps
internal documents, and questions that may name colleagues or customers, inside the company.

## Run it

Node 24 or later, [Ollama](https://ollama.com/download), and about 4 GB of disk space and 8 GB of memory for the two
models.

```sh
ollama pull qwen3:4b-instruct   # answers, 2.5 GB
ollama pull bge-m3              # search, 1.2 GB
npm install
npm run index      # embeds the handbook into data/index.json
npm start          # http://127.0.0.1:4500
npm test           # 12 tests; they do not need Ollama
npm run eval       # scores eval/questions.json, writes eval/results.md
```

Ollama must be running (`ollama serve`, or its desktop app). Change models with `CHAT_MODEL`, `EMBED_MODEL` and
`OLLAMA_HOST`; after changing `EMBED_MODEL`, run `npm run index` again (the server refuses an index built with
another model).

## How it works

1. **Split.** `npm run index` cuts each handbook page into one section per `##` heading: 28 sections across 8 pages.
2. **Embed.** Each section, prefixed with its page title and heading, becomes a vector with
   [bge-m3](https://ollama.com/library/bge-m3), a multilingual embedding model that handles Vietnamese.
3. **Search.** A question is embedded the same way, and the 4 closest sections by cosine similarity are kept. With
   28 sections, a plain loop in memory is enough.
4. **Answer.** [Qwen3 4B Instruct](https://ollama.com/library/qwen3) gets the numbered sections and a short set of
   rules (`src/answer.ts`): use only these passages, apply them to the case asked about, answer first in at most 3
   sentences, cite each point as `[n]`, and write exactly "Tài liệu không đề cập." or "The documents do not mention
   this." when nothing is relevant. Temperature is 0.
5. **Check.** Only citations that point at a retrieved section are listed as sources, and an answer counts as a
   refusal only when the refusal sentence is the whole answer.

The page (`public/`) is plain HTML and JavaScript served by `node:http`. It shows each answer with its sources and,
under "Sections searched", every section the model saw with its similarity score.

## The handbook

`handbook/` is the invented staff handbook of "CÔNG TY CP THƯƠNG MẠI MẪU B (DỮ LIỆU MẪU)", written in Vietnamese:
working hours and remote work, leave, travel expenses, cash advances, purchasing, security and AI tools, equipment,
training. It is not any real company's policy. Replace it with your own Markdown files and run `npm run index`.

## Measured

Apple M2 with 16 GB of memory, Ollama 0.40.25, Node 24.24.0, 22 December 2026 (UTC).

| Question set | Right section found | Correct answer with a source | Refused when it should | Median time | Slowest |
| --- | --- | --- | --- | --- | --- |
| `eval/questions.json`, 22 questions | 19 of 19 | 19 of 19 | 3 of 3 | 1.3 s | 2.4 s |
| `eval/holdout.json`, 12 questions | 10 of 10 | 10 of 10 | 2 of 2 | 1.7 s | 4.5 s |

- **The first set was used for tuning.** Its first run scored 16 of 19 answers. The fixes were the rule about
  applying catch-all groups ("other provinces" covers Đà Nẵng) and comparing amounts, asking for the answer
  language explicitly, a stricter refusal check, and rewriting `(1)` citations to `[1]`.
- **The held-out set was written after tuning and run once**, with no changes after it. Full answers are in
  `eval/results.md` and `eval/results-holdout.md`.
- An answer counts as correct when it contains the expected fact (a pattern per question) and cites at least one
  source. Every answer was also read, not only pattern-matched: one held-out answer says "3 days in advance" where the handbook says
  3 *working* days, which the pattern accepted.
- **Nothing leaves the machine.** While answering, the browser talked only to `127.0.0.1:4500` (Chrome's network
  log) and Ollama held connections only to `127.0.0.1` (`lsof`).
- Indexing the 28 sections took 3.2 seconds.

## Limits

- A 4-billion-parameter model is small. It can miss nuance, as with "working days" above, and 34 questions are a
  spot check, not proof. A real deployment needs a larger question set drawn from what staff actually ask, and a
  person who owns the handbook reviewing the misses.
- The search is a loop over vectors in memory. Thousands of documents would need a vector index such as pgvector,
  plus re-indexing when a policy changes.
- No login, no access control by department, no conversation history. Every question stands alone.
- The server listens only on `127.0.0.1` and is not hardened for the internet.

## Stack

TypeScript run directly by Node 24, `node:http`, `node:test`, Ollama with qwen3:4b-instruct (Apache 2.0) and bge-m3
(MIT). No runtime dependencies.
