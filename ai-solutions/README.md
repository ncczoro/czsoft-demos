# AI solutions: 50 working demos in Rust

Fifty small programs that show where AI helps a Vietnamese business, and how to make it safe to rely on: reading
chat orders and invoices, answering from documents with citations, forecasting with Tết, scoring leads, guarding
prompts, putting accents back on Vietnamese text. They are one Cargo workspace. Each folder has its own README
with what the code guarantees, how to run it, what was measured and where it stops working.

Shown on the CZsoft site at [czsoft.fyi/en/ai-solutions](https://czsoft.fyi/en/ai-solutions)
(Vietnamese: [czsoft.fyi/giai-phap-ai](https://czsoft.fyi/giai-phap-ai)).

## Rules every demo follows

1. **The model proposes, code decides.** A model reads, extracts, classifies or writes; code checks the result
   against a schema, the source text and the business rules before anything happens. Amounts, dates and totals
   are computed in code.
2. **A person approves anything that moves money or changes records.**
3. **No model where none is needed.** 27 of the 50 use statistics, Naive Bayes, logistic regression, k-means,
   n-grams or rules, and no model at all. 22 use a language model and 1 a vision model, where language or vision
   is the hard part.
4. **Synthetic data only.** Companies and people are invented ("Mẫu", sample), phone numbers look like
   `0900 000 xxx` and tax codes like `000000000x`.
5. **Tests run offline.** Model calls are replaced by scripted answers, so `cargo test` needs no key and no
   network.
6. **Numbers are measured** by a command in the demo's folder, with the date and the model. A change made after
   seeing a test set is reported in that demo's README.

## Run them

You need Rust 1.88 or later ([rustup.rs](https://rustup.rs)).

```sh
cargo test --workspace                       # every demo's tests, no model needed
cargo run --release -p vn-amounts            # a demo without a model
cargo run --release -p message-triage        # another one
cargo run --release -p cited-answers         # a demo with a model: see Models below
```

## Models

The demos that need a model use Claude or a local model through [Ollama](https://ollama.com), chosen from the
environment. Tests need neither.

**Claude.** Sign in with the Anthropic CLI and pass the token, or use an API key:

```sh
ant auth login
export ANTHROPIC_AUTH_TOKEN=$(ant auth print-credentials --access-token)
# or: export ANTHROPIC_API_KEY=sk-ant-...
```

The default model is `claude-opus-5-5`; set `CZAI_MODEL` to use another. Requests use API version `2026-10-21`.
On the models that support them, server-side fallbacks are on (`fallbacks: "default"`): if Claude declines a
request for safety reasons, the API answers it with a fallback model instead. To turn them off, edit
`uses_fallbacks` in `czai/src/llm.rs`.

**A local model.** Nothing leaves the machine:

```sh
ollama pull qwen3:4b-instruct        # language demos
ollama pull qwen3-vl:4b-instruct     # meter-reading (vision)
export CZAI_BACKEND=ollama
```

Local models run at temperature 0. `CZAI_OLLAMA_MODEL`, `CZAI_OLLAMA_VISION_MODEL` and `OLLAMA_HOST` change the
models and the server.

Without `CZAI_BACKEND`, a demo uses Claude when a key or token is set, then Ollama if it answers on
`127.0.0.1:11434`. The results in the READMEs were measured with `qwen3:4b-instruct` on a laptop, because no
Claude key was available on the day; a larger model will do better on the model-dependent figures.

## The 50 demos

### Documents and data entry

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 1 | [chat-order-taker](chat-order-taker) | Turns chat orders ("cho chị 2 thùng nước suối…") into order lines from the catalogue; asks when unsure | Structured extraction, fuzzy catalogue match | language |
| 2 | [po-invoice-match](po-invoice-match) | Three-way match of purchase order, goods receipt and invoice; flags short deliveries and price changes | Rules, model maps unmatched item names | language |
| 3 | [bank-reconciliation](bank-reconciliation) | Matches bank transfers to open invoices from amount, reference and payer name | Scored fuzzy matching | none |
| 4 | [quotation-compare](quotation-compare) | Reads three supplier quotes in free text and compares them on the same units, VAT and delivery | Structured extraction, unit normalisation | language |
| 5 | [form-extractor](form-extractor) | Fills a supplier form from a free-text registration; every value must be quoted from the source | Grounded extraction | language |

### Search and knowledge

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 6 | [cited-answers](cited-answers) | Answers from a handbook and cites passages; quotes are checked word for word | BM25 retrieval, grounded answers | language |
| 7 | [text-to-sql](text-to-sql) | Questions in Vietnamese or English become read-only SQL over a sales database | Text-to-SQL with a guard | language |
| 8 | [duplicate-finder](duplicate-finder) | Finds near-duplicate tickets and documents | MinHash, LSH | none |
| 9 | [meeting-actions](meeting-actions) | Turns a transcript into decisions and action items, each tied to the line it came from | Grounded extraction | language |
| 10 | [policy-diff](policy-diff) | Explains what changed between two versions of a policy, change by change | Sentence diff, model explanations | language |

### Customer service

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 11 | [message-triage](message-triage) | Sorts customer messages, with or without accents, by intent and urgency | Naive Bayes | none |
| 12 | [reply-drafts](reply-drafts) | Drafts replies for staff; a draft with a number not in the order facts is rejected | Generation, fact check | language |
| 13 | [review-insights](review-insights) | Scores reviews by aspect (food, service, price, delivery), handling negation | Aspect lexicon | none |
| 14 | [escalation-radar](escalation-radar) | Flags chats likely to escalate and explains why | Weighted signals | none |
| 15 | [feedback-themes](feedback-themes) | Groups feedback into themes and names them from their top words | TF-IDF, k-means | none |

### Sales and marketing

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 16 | [lead-scoring](lead-scoring) | Scores leads and shows the top reasons for each score | Logistic regression | none |
| 17 | [customer-segments](customer-segments) | Segments customers by recency, frequency and spend | RFM, k-means | none |
| 18 | [product-recommender](product-recommender) | "Bought together" recommendations, measured against best sellers | Item-item similarity | none |
| 19 | [listing-writer](listing-writer) | Writes product listings in two languages; claims not in the spec sheet are rejected | Generation, claim check | language |
| 20 | [churn-risk](churn-risk) | Finds subscribers likely to cancel, with reasons | Logistic regression | none |

### Operations and supply chain

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 21 | [demand-forecast](demand-forecast) | Weekly sales forecast that knows Tết moves every year | Holt-Winters with holiday effect | none |
| 22 | [reorder-points](reorder-points) | Reorder points and safety stock from forecast error, checked by simulation | Statistics, simulation | none |
| 23 | [machine-anomalies](machine-anomalies) | Spots unusual sensor readings before a breakdown | EWMA, z-scores | none |
| 24 | [shift-roster](shift-roster) | Builds a staff roster that respects skills, hours and rest | Constraint search | none |
| 25 | [sku-matcher](sku-matcher) | Matches supplier product names to your SKUs | Character n-gram similarity | none |
| 26 | [meter-reading](meter-reading) | Reads electricity meter photos and checks them against past readings | Vision model, plausibility checks | vision |

### Finance and risk

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 27 | [expense-audit](expense-audit) | Checks expense claims against policy and flags unusual ones | Rules, robust statistics | none |
| 28 | [cod-risk](cod-risk) | Predicts which cash-on-delivery orders will be refused | Logistic regression | none |
| 29 | [cashflow-forecast](cashflow-forecast) | 13-week cash forecast with a range, from how each customer really pays | Monte Carlo | none |
| 30 | [duplicate-payments](duplicate-payments) | Catches invoices entered or paid twice | Fuzzy matching | none |
| 31 | [collections-assistant](collections-assistant) | Ranks overdue invoices and drafts reminders whose amounts and dates are checked | Scoring, generation, fact check | language |

### HR and internal teams

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 32 | [cv-parser](cv-parser) | Turns CVs into structured profiles with quotes; never ranks people | Grounded extraction | language |
| 33 | [interview-kit](interview-kit) | Builds an interview plan where every question traces to the job description | Generation, coverage check | language |
| 34 | [role-aware-answers](role-aware-answers) | HR answers that respect who may read which document | Access control before retrieval | language |
| 35 | [timesheet-check](timesheet-check) | Finds overlaps, long days and missing breaks in timesheets | Rules, statistics | none |
| 36 | [onboarding-agent](onboarding-agent) | An agent that runs a new starter's checklist; system access waits for a manager | Tool-calling agent, approval gate | language |

### Agents and automation

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 37 | [mcp-business-server](mcp-business-server) | Gives Claude read-only access to stock, orders and prices through MCP | MCP server (2026-07-28 and 2025-11-25) | language |
| 38 | [purchase-agent](purchase-agent) | Turns purchase requests into draft orders within budget; large ones wait for approval | Tool-calling agent, approval gate | language |
| 39 | [kpi-report-writer](kpi-report-writer) | Writes the monthly report; every number in the text is checked against the data | Generation, number check | language |
| 40 | [data-cleaner](data-cleaner) | The model plans clean-up steps from a fixed list; code applies and reports them | Planning with a closed action set | language |
| 41 | [log-triage](log-triage) | Groups error logs into templates and finds new spikes | Drain-style template mining | none |

### AI safety and governance

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 42 | [pii-redactor](pii-redactor) | Masks Vietnamese personal data before text goes to a model, and restores it after | Recognisers, reversible tokens | none |
| 43 | [injection-guard](injection-guard) | Flags prompt-injection attempts in Vietnamese and English | Rules, Naive Bayes | none |
| 44 | [llm-gateway](llm-gateway) | One door to models: team budgets, redaction, caching and an audit log without content | Policy proxy | language |
| 45 | [grounding-check](grounding-check) | Marks sentences in an answer that the sources do not support | Overlap and number checks | none |
| 46 | [prompt-eval](prompt-eval) | Runs a prompt against a fixed test set and compares versions before release | Evaluation harness | language |

### Vietnamese language

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 47 | [diacritics-restore](diacritics-restore) | Puts the accents back on Vietnamese typed without them | n-gram language model, Viterbi | none |
| 48 | [vn-amounts](vn-amounts) | Reads "2tr5", "500k", "1 tỷ 2" and writes amounts in words for invoices | Rule-based parsing | none |
| 49 | [address-normalizer](address-normalizer) | Cleans addresses and maps the 63 old provinces to the 34 new ones | Parsing, lookup | none |
| 50 | [glossary-translate](glossary-translate) | Translates with the company glossary enforced and numbers preserved | Generation, term check | language |

## The shared core

[`czai`](czai) holds what the demos share:
- one model interface, with Claude, Ollama and scripted answers for tests;
- a tool-calling loop where code checks every call before it runs;
- a JSON-schema check for model output;
- BM25 and TF-IDF search;
- Vietnamese text helpers: accent folding, and numbers in Vietnamese and English formats;
- statistics, small machine-learning pieces (Naive Bayes, a seeded random generator) and dates.

It is about 2,200 lines without its tests, so each demo shows the whole loop without a framework.

Code is MIT-licensed. See [LICENSE](../LICENSE).

---

# Giải pháp AI: 50 dự án mẫu bằng Rust

Năm mươi chương trình nhỏ, chạy được, cho thấy AI giúp được gì cho doanh nghiệp Việt Nam và làm sao để tin cậy
được: đọc đơn hàng qua tin nhắn và hóa đơn, trả lời từ tài liệu có trích nguồn, dự báo có Tết, chấm điểm khách
hàng tiềm năng, chặn tấn công prompt, thêm dấu cho tiếng Việt gõ không dấu. Mô hình đề xuất, mã nguồn quyết
định: mọi con số, số tiền và ngày tháng được kiểm tra bằng code. 27 dự án không cần mô hình nào. Các dự án còn
lại chạy với Claude hoặc mô hình chạy tại máy qua Ollama. Kiểm thử (`cargo test --workspace`) không cần mạng.
Chỉ dùng dữ liệu tổng hợp.
