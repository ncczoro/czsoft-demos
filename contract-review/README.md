# Contract review · Đọc nhanh hợp đồng

Paste a Vietnamese business contract. A local model fills in 13 key terms: value, VAT, payment term, deposit,
duration, renewal, notice, penalty, liability cap, disputes, confidentiality, warranty and supplier. For each one it
copies the sentence it relied on. Code then checks that each sentence really is in the contract and is about that
term, and applies the buyer's internal checklist. The model runs on your own computer through
[Ollama](https://ollama.com): the contract is not sent anywhere.

Dán một hợp đồng kinh tế tiếng Việt. Mô hình chạy trên máy điền 13 điều khoản chính và chép lại câu gốc của từng điều;
mã kiểm tra câu đó có thật trong hợp đồng và đúng là nói về điều khoản đó, rồi đối chiếu với danh mục kiểm tra nội bộ
của bên mua. Hợp đồng không gửi ra ngoài.

**This is not legal advice.** The checklist is the internal rule set of an invented company, used to decide what its
legal or finance team should read first.

## Why

Small companies sign many supplier contracts and read them in a hurry. The terms that cost money later, such as a
high penalty, a silent automatic renewal or disputes abroad, sit in different places in every contract. A model can
find them fast, but a model that is wrong in a confident tone is dangerous here. So every value comes with its source
sentence, code rejects a sentence that is not in the contract or not about the term, and the checklist is plain code
that gives the same flags for the same terms every time.

## Run it

Node 24 or later, [Ollama](https://ollama.com/download), about 2.5 GB of disk space and 8 GB of memory.

```sh
ollama pull qwen3:4b-instruct   # 2.5 GB
npm install
npm start          # http://127.0.0.1:4506
npm test           # 10 tests; they do not need Ollama
npm run eval       # reviews the 12 tuning contracts, writes eval/results-contracts.md
npm run contracts  # rebuilds the synthetic contracts and their true values
```

Change the model with `CHAT_MODEL` and the server with `OLLAMA_HOST`.

## How it works

1. **Structured output** (`src/fields.ts`, `src/review.ts`). The model gets the contract and a JSON schema through
   Ollama's `format` option, so its answer always parses. Each term is `{ quote, value }`, quote first, so the model
   copies the sentence before it decides the value. Numbers are whole numbers: under a schema this 4B model sometimes
   wrote broken decimals (`12.000…e-2000…`, which parses as 0).
2. **Evidence checks.** A quote must appear in the contract, ignoring case, spacing and Markdown. And for eight terms
   it must be about that term: a payment term quoted from the sentence about issuing invoices, or a notice period
   quoted from the sentence about maintenance schedules, is dropped and marked for a person to check. A value with no
   quote is not trusted either.
3. **The checklist** (`src/checklist.ts`) of the invented buyer, CÔNG TY TNHH MẪU H:

   | Flag | When |
   | --- | --- |
   | High | Penalty above 8%; disputes resolved abroad |
   | Medium | Payment within fewer than 30 days or no period given; advance payment above 30%; automatic renewal with less than 30 days' notice; no cap on compensation |
   | Low | Warranty shorter than 12 months; no confidentiality clause |
   | Note | Value of 500 million VND or more needs the director's approval |

4. **The page** shows the flags, each term with its quote and evidence status, and the contract with the quoted
   sentences highlighted.

## The contracts

`scripts/make-contracts.ts` writes 20 synthetic contracts between CÔNG TY TNHH MẪU H and invented suppliers, with
their true values in `eval/`. Each clause has several wordings: numbers in digits and in words ("sáu mươi (60) ngày"),
values in đồng, triệu or tỷ or in a table, durations as months, years or a date range, some sentences in English. Every
contract also holds distractors: "Bên B xuất hoá đơn trong vòng 5 ngày" next to the payment term, "thông báo lịch bảo
trì trước 3 ngày" next to the notice period. **The 8 held-out contracts use only wordings that the 12 tuning contracts
never use.**

## Measured

Apple M2 with 16 GB of memory, Ollama 0.40.25, qwen3:4b-instruct at temperature 0, Node 24.24.0, 23 December 2026
(UTC). A term is right when it equals the true value exactly (supplier names ignore case and the "(DỮ LIỆU MẪU)"
marker).

| Set | Terms right | Contracts with exactly the right flags | Quotes in the contract and on topic | Median time |
| --- | --- | --- | --- | --- |
| `eval/contracts.json`, 12 contracts, first run | 148 of 156 (95%) | 10 of 12 | 138 of 138 | 22.5 s |
| `eval/contracts.json`, after tuning | 156 of 156 | 12 of 12 | 135 of 137 | 22.0 s |
| `eval/holdout.json`, 8 contracts, new wordings, run once | 99 of 104 (95%) | 6 of 8 | 79 of 84 | 21.5 s |

- **Both sets were committed before any review code** (see the commit history). The held-out run is in
  `eval/results-holdout.md`. Its first attempt stopped after 4 of 8 contracts when the local Ollama server shut down;
  it was started again from the beginning with no change to the code.
- **Tuning was one round:** the quote-topic check, a clearer description of "liability capped at the contract value"
  (read as no cap twice), and comparing supplier names without the sample-data marker (a scoring fix). The topic
  check turned two distractor answers (5 days to issue an invoice taken as the payment term, a 3-day maintenance notice
  taken as the notice period) into "not stated, check it".
- **Held-out misses, all five:**
  - a 40% advance written only in words ("bốn mươi phần trăm") was read as no advance, so a medium flag was missed;
  - a 90-day renewal notice was missed and the model quoted the maintenance sentence instead, so a renewal flag was
    raised that should not have been;
  - VAT was guessed twice where the contract does not say whether the value includes it (once in a sentence, once in a
    table);
  - a contract running from 01/02/2027 to 31/01/2028 was read as 24 months, not 12.
- **The quote checks held:** in the held-out set they rejected 5 quotes taken from distractor sentences. In four
  contracts this turned a wrong answer into the right one ("not stated"); in the fifth the real value, 90 days, was
  elsewhere and was missed.
- **Nothing leaves the machine.** The page talks only to its own server (Chrome's network log); the server talks only
  to Ollama on `127.0.0.1`.

## Limits

- 20 generated contracts with 13 terms are a test of the method, not of real contracts. Real ones are longer, scanned,
  amended by appendices and full of cross-references. A real deployment needs a set of the company's own past
  contracts with terms filled in by its legal team, and a person reading every flagged contract.
- A 4B model makes date arithmetic and number-word mistakes, as above. Terms that feed a flag could be computed by code
  from the quote (dates, number words) rather than by the model.
- The checklist is a fixed rule set. It does not know the law, the deal or the supplier.
- Plain text only: no PDF or scan reading (see the receipt reader for photos). The server listens only on `127.0.0.1`
  and is not hardened for the internet.

## Stack

TypeScript run directly by Node 24, `node:http`, `node:test`, Ollama structured outputs with qwen3:4b-instruct
(Apache 2.0). Plain JavaScript and CSS in the browser. No runtime dependencies.
