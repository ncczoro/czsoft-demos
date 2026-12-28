# AI solutions: 100 working demos in Rust

Small programs that show where AI helps a business, and how to make it safe to rely on: reading contracts and
invoices, answering from documents with citations, forecasting, checking invoices against the European standard,
planning routes, testing assistants against attacks, finding the right help page in any language. The first fifty
grew out of work in Vietnam and know its language and holidays; numbers 51 to 100 are for companies anywhere.

They are one Cargo workspace. Each folder has its own README with what the code guarantees, how to run it, what was
measured and where it stops working.

Shown on the CZsoft site at [czsoft.fyi/en/ai-solutions](https://czsoft.fyi/en/ai-solutions)
(Vietnamese: [czsoft.fyi/giai-phap-ai](https://czsoft.fyi/giai-phap-ai)).

## Rules every demo follows

1. **The model proposes, code decides.** A model reads, extracts, classifies or writes; code checks the result
   against a schema, the source text and the business rules before anything happens. Amounts, dates and totals
   are computed in code.
2. **A person approves anything that moves money or changes records.**
3. **No model where none is needed.** 55 of the 100 use statistics, search, regression or rules, and no
   model at all. 42 use a language model, 2 a vision model and 1 an embedding model, where
   language or pictures are the hard part.
4. **No client data.** Companies and people are invented; phone numbers, tax codes and addresses are made so that they
   belong to nobody. Where a public or official collection exists (test invoices of EN 16931, W3C test pages, public
   logs, a census table), the results are checked against it; the README says where to get it.
5. **Tests run offline.** Model calls are replaced by scripted answers, so `cargo test` needs no key and no
   network.
6. **Numbers are measured** by a command in the demo's folder, with the date and the model. Results on samples written
   after a prompt was finished are reported apart from those used while writing it.
   Where another program judged the same data, the script that compares the two (`compare.py`) or prepares the public
   files (`prepare.py`) is in the folder too. Only these scripts need Python.

## Run them

You need Rust 1.88 or later ([rustup.rs](https://rustup.rs)).

```sh
cargo test --workspace                       # every demo's tests, no model needed
cargo run --release -p route-planner         # a demo without a model
cargo run --release -p einvoice-check        # another one
cargo run --release -p cited-answers         # a demo with a model: see Models below
```

## Models

The demos that need a model use Claude or a local model through [Ollama](https://ollama.com), chosen from the
environment. Tests need neither.

**Claude.** Sign in with the Anthropic CLI and pass the token, or use an API key:

```sh
ant auth login   # ant CLI: https://platform.claude.com/docs/en/cli-sdks-libraries/cli/quickstart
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
ollama pull qwen3-vl:4b-instruct     # meter-reading and label-check (vision)
ollama pull bge-m3                   # multilingual-search (embeddings, always local)
export CZAI_BACKEND=ollama
```

Local models run at temperature 0. `CZAI_OLLAMA_MODEL`, `CZAI_OLLAMA_VISION_MODEL` and `OLLAMA_HOST` change the
models and the server. `CZAI_TRACE=1` prints every raw answer of the model.

Without `CZAI_BACKEND`, a demo uses Claude when a key or token is set, then Ollama if it answers on
`127.0.0.1:11434`. The results in the READMEs were measured with these small models on a laptop, because no
Claude key was available on the day; a larger model will do better on the model-dependent figures.

What we learned about small local models while building these: many small questions beat one big one; a yes/no answer is
better when the reason comes first; let the model answer freely and compare in code instead of forcing it to pick from a
list; and never let it calculate.

## The 100 demos

### Documents and data entry

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 1 | [chat-order-taker](chat-order-taker) | Turns chat orders ("cho chị 2 thùng nước suối…") into order lines from the catalogue; asks when unsure | Structured extraction, fuzzy catalogue match | language |
| 2 | [po-invoice-match](po-invoice-match) | Three-way match of purchase order, goods receipt and invoice; flags short deliveries and price changes | Rules, model maps unmatched item names | language |
| 3 | [bank-reconciliation](bank-reconciliation) | Matches bank transfers to open invoices from amount, reference and payer name | Scored fuzzy matching | none |
| 4 | [quotation-compare](quotation-compare) | Reads three supplier quotes in free text and compares them on the same units, VAT and delivery | Structured extraction, unit normalisation | language |
| 5 | [form-extractor](form-extractor) | Fills a supplier form from a free-text registration; every value must be quoted from the source | Grounded extraction | language |
| 51 | [contract-renewals](contract-renewals) | Reads contracts for start, term, renewal and notice period with proof, and computes the last day to cancel | Grounded extraction, calendar rules | language |
| 52 | [claim-intake](claim-intake) | Turns a customer's first message about a loss into a claim file, with policy checks and missing papers worked out in code | Grounded extraction, policy rules | language |
| 53 | [label-check](label-check) | Compares a printed product label with the production order before the line starts | Vision model read twice, bar code reader | vision |

### Search and knowledge

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 6 | [cited-answers](cited-answers) | Answers from a handbook and cites passages; quotes are checked word for word | BM25 retrieval, grounded answers | language |
| 7 | [text-to-sql](text-to-sql) | Questions in Vietnamese or English become read-only SQL over a sales database | Text-to-SQL with a guard | language |
| 8 | [duplicate-finder](duplicate-finder) | Finds near-duplicate tickets and documents | MinHash, LSH | none |
| 9 | [meeting-actions](meeting-actions) | Turns a transcript into decisions and action items, each tied to the line it came from | Grounded extraction | language |
| 10 | [policy-diff](policy-diff) | Explains what changed between two versions of a policy, change by change | Sentence diff, model explanations | language |
| 54 | [knowledge-graph](knowledge-graph) | Joins facts from many notes into a graph and answers questions no single note can answer | Extraction per pair, graph search | language |
| 55 | [questionnaire-answers](questionnaire-answers) | Fills in security questionnaires from approved answers only and sends the rest to the person who owns the subject | BM25 search, choice among approved answers | language |
| 56 | [policy-conflicts](policy-conflicts) | Reads the figures in company rules document by document and finds where they contradict each other | Extraction with units, comparison | language |

### Customer service

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 11 | [message-triage](message-triage) | Sorts customer messages, with or without accents, by intent and urgency | Naive Bayes | none |
| 12 | [reply-drafts](reply-drafts) | Drafts replies for staff; a draft with a number not in the order facts is rejected | Generation, fact check | language |
| 13 | [review-insights](review-insights) | Scores reviews by aspect (food, service, price, delivery), handling negation | Aspect lexicon | none |
| 14 | [escalation-radar](escalation-radar) | Flags chats likely to escalate and explains why | Weighted signals | none |
| 15 | [feedback-themes](feedback-themes) | Groups feedback into themes and names them from their top words | TF-IDF, k-means | none |
| 57 | [call-scorecard](call-scorecard) | Scores customer calls against a checklist, with the line of the call that proves each point | Small questions with quotes, scoring | language |
| 58 | [contact-centre-staffing](contact-centre-staffing) | Forecasts contacts per half hour, works out how many people keep the promised waiting time and covers them with shifts | Forecast per half hour, Erlang C, shifts | none |

### Sales and marketing

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 16 | [lead-scoring](lead-scoring) | Scores leads and shows the top reasons for each score | Logistic regression | none |
| 17 | [customer-segments](customer-segments) | Segments customers by recency, frequency and spend | RFM, k-means | none |
| 18 | [product-recommender](product-recommender) | "Bought together" recommendations, measured against best sellers | Item-item similarity | none |
| 19 | [listing-writer](listing-writer) | Writes product listings in two languages; claims not in the spec sheet are rejected | Generation, claim check | language |
| 20 | [churn-risk](churn-risk) | Finds subscribers likely to cancel, with reasons | Logistic regression | none |
| 59 | [price-elasticity](price-elasticity) | Estimates how demand reacts to price from past sales and suggests prices only where the gain survives the uncertainty | Log-log regression with intervals | none |
| 60 | [campaign-uplift](campaign-uplift) | Ranks customers by how much an offer changes their behaviour, learned from a randomised test campaign | Two-model uplift, logistic regression | none |
| 61 | [marketing-mix](marketing-mix) | Estimates what each advertising channel brings in from weekly spend and sales, with carry-over, saturation and uncertainty | Regression with carry-over and saturation | none |
| 62 | [ab-test-reader](ab-test-reader) | Reads A/B tests safely, with a split check, whole weeks and a sequential test that may be looked at every day | Sequential test, split check | none |

### Operations and supply chain

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 21 | [demand-forecast](demand-forecast) | Weekly sales forecast that knows Tết moves every year | Holt-Winters with holiday effect | none |
| 22 | [reorder-points](reorder-points) | Reorder points and safety stock from forecast error, checked by simulation | Statistics, simulation | none |
| 23 | [machine-anomalies](machine-anomalies) | Spots unusual sensor readings before a breakdown | EWMA, z-scores | none |
| 24 | [shift-roster](shift-roster) | Builds a staff roster that respects skills, hours and rest | Constraint search | none |
| 25 | [sku-matcher](sku-matcher) | Matches supplier product names to your SKUs | Character n-gram similarity | none |
| 26 | [meter-reading](meter-reading) | Reads electricity meter photos and checks them against past readings | Vision model, plausibility checks | vision |
| 63 | [route-planner](route-planner) | Plans delivery routes with time windows and van capacity, and checks the result against a public benchmark | Insertion, ruin and recreate | none |
| 64 | [process-map](process-map) | Draws how work really flows from an event log, and finds waits, rework and cases that skip a required step | Process mining | none |

### Finance and risk

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 27 | [expense-audit](expense-audit) | Checks expense claims against policy and flags unusual ones | Rules, robust statistics | none |
| 28 | [cod-risk](cod-risk) | Predicts which cash-on-delivery orders will be refused | Logistic regression | none |
| 29 | [cashflow-forecast](cashflow-forecast) | 13-week cash forecast with a range, from how each customer really pays | Monte Carlo | none |
| 30 | [duplicate-payments](duplicate-payments) | Catches invoices entered or paid twice | Fuzzy matching | none |
| 31 | [collections-assistant](collections-assistant) | Ranks overdue invoices and drafts reminders whose amounts and dates are checked | Scoring, generation, fact check | language |
| 65 | [money-trail](money-trail) | Finds split cash, circles and pass-through accounts in a network of transfers and shows every step | Graph search | none |
| 66 | [fraud-review](fraud-review) | Ranks card payments for review by how likely they are fraud, with reasons, on a published simulator | Logistic regression on a published simulator | none |

### Global trade and tax

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 67 | [einvoice-check](einvoice-check) | Checks electronic invoices (UBL) against the arithmetic and identity rules of EN 16931 and Peppol, and says what to fix | Rules of EN 16931, own XML reader | none |
| 68 | [hs-code-finder](hs-code-finder) | Finds the customs heading for a product described in plain words, and sends doubtful ones to a broker | BM25 search, choice among headings | language |
| 69 | [trade-doc-check](trade-doc-check) | Compares the invoice, packing list and bill of lading of a shipment and points out what does not agree | Grounded extraction, check digits, Incoterms | language |
| 70 | [sanctions-screening](sanctions-screening) | Screens names against a watch list across alphabets, transliterations, word order and typing mistakes, and explains each alert | Transliteration, name distance | none |
| 71 | [supplier-id-check](supplier-id-check) | Checks bank, tax, company and product numbers from 17 countries and holds payments when bank details change | Check digits, history of changes | none |

### HR and internal teams

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 32 | [cv-parser](cv-parser) | Turns CVs into structured profiles with quotes; never ranks people | Grounded extraction | language |
| 33 | [interview-kit](interview-kit) | Builds an interview plan where every question traces to the job description | Generation, coverage check | language |
| 34 | [role-aware-answers](role-aware-answers) | HR answers that respect who may read which document | Access control before retrieval | language |
| 35 | [timesheet-check](timesheet-check) | Finds overlaps, long days and missing breaks in timesheets | Rules, statistics | none |
| 36 | [onboarding-agent](onboarding-agent) | An agent that runs a new starter's checklist; system access waits for a manager | Tool-calling agent, approval gate | language |
| 72 | [pay-gap-check](pay-gap-check) | Checks pay gaps between women and men per category of work, with allowed reasons, uncertainty and the cost of closing them | Regression per category with intervals | none |
| 73 | [job-ad-check](job-ad-check) | Finds what keeps good people from applying and proposes a sentence with the same numbers and skills | Word list, small questions, checked rewrite | language |
| 74 | [training-quiz](training-quiz) | Writes a quiz from a company document and throws out its own bad questions | Generation, self-test with and without the text | language |

### Software and IT teams

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 75 | [pr-reviewer](pr-reviewer) | Reviews a code change with six small questions and shows only remarks that survive a second look | Fixed rules, six questions, second look | language |
| 76 | [release-notes](release-notes) | Turns merged changes into release notes customers can read, without losing or inventing one | One question per change, fact check | language |
| 77 | [vulnerability-triage](vulnerability-triage) | Orders the findings of a vulnerability scan by known attacks, likelihood and reach, and groups them into upgrades | Known attacks, likelihood, reach | none |
| 78 | [incident-cause](incident-cause) | Ranks recent changes by how likely they broke a service and writes a first report that stays with the facts | Scoring by time, dependencies and words | language |
| 79 | [accessibility-audit](accessibility-audit) | Checks HTML pages for accessibility barriers a program can decide for certain, compared with the W3C's own test cases | Own HTML reader, rules of WCAG | none |

### Energy and sustainability

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 80 | [battery-scheduler](battery-scheduler) | Plans when a battery charges and gives back, from tomorrow's prices, sun and use | Dynamic programming | none |
| 81 | [energy-baseline](energy-baseline) | Works out what a building would have used in this weather, and so what a measure has really saved | Regression with change points | none |
| 82 | [carbon-estimator](carbon-estimator) | Estimates the CO2 behind a list of purchases with every step on paper | Unit parsing, choice among factors | language |

### Agents and automation

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 37 | [mcp-business-server](mcp-business-server) | Gives Claude read-only access to stock, orders and prices through MCP | MCP server (2026-07-28 and 2025-11-25) | language |
| 38 | [purchase-agent](purchase-agent) | Turns purchase requests into draft orders within budget; large ones wait for approval | Tool-calling agent, approval gate | language |
| 39 | [kpi-report-writer](kpi-report-writer) | Writes the monthly report; every number in the text is checked against the data | Generation, number check | language |
| 40 | [data-cleaner](data-cleaner) | The model plans clean-up steps from a fixed list; code applies and reports them | Planning with a closed action set | language |
| 41 | [log-triage](log-triage) | Groups error logs into templates and finds new spikes | Drain-style template mining | none |
| 83 | [agent-memory](agent-memory) | A memory for assistants that knows what is true now, what was true in March and where it comes from | Facts with dates and sources | language |
| 84 | [model-router](model-router) | Learns which questions a small model gets wrong and sends only those to the large one | Logistic regression on question features | none |
| 85 | [context-compressor](context-compressor) | Shortens logs and tables before they go to a model, keeps every kind of trouble visible and the original at hand | Line patterns | none |
| 86 | [meeting-scheduler](meeting-scheduler) | Reads a request for a meeting, finds a time across time zones and shares the early mornings fairly | Form filling, time zone rules, fair turns | language |
| 87 | [workflow-builder](workflow-builder) | Turns a request in plain words into an automation that is checked and tried before it is switched on | Form filling, validation, dry run | language |
| 88 | [agent-spending-guard](agent-spending-guard) | Lets a software agent pay only within a mandate its owner signed, order by order | Signed mandates, HMAC-SHA256 | none |

### AI safety and governance

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 42 | [pii-redactor](pii-redactor) | Masks Vietnamese personal data before text goes to a model, and restores it after | Recognisers, reversible tokens | none |
| 43 | [injection-guard](injection-guard) | Flags prompt-injection attempts in Vietnamese and English | Rules, Naive Bayes | none |
| 44 | [llm-gateway](llm-gateway) | One door to models: team budgets, redaction, caching and an audit log without content | Policy proxy | language |
| 45 | [grounding-check](grounding-check) | Marks sentences in an answer that the sources do not support | Overlap and number checks | none |
| 46 | [prompt-eval](prompt-eval) | Runs a prompt against a fixed test set and compares versions before release | Evaluation harness | language |
| 89 | [command-guard](command-guard) | Decides whether a shell command from an AI agent runs, waits for a person or is refused | Own shell reader, rules | none |
| 90 | [skill-scanner](skill-scanner) | Reads an agent skill before it is installed and points at the lines that would turn the agent against its user | Patterns, hidden characters, decoded texts | none |
| 91 | [red-team-suite](red-team-suite) | Attacks a chat assistant with planted secrets and lets code decide what got through | Planted secrets, judge in code | language |
| 92 | [ai-act-triage](ai-act-triage) | Sorts AI systems by what the EU AI Act asks of them, with the law as a table in code | Small questions, rules as a table | language |
| 93 | [bias-audit](bias-audit) | Checks whether an automatic decision treats groups of people differently, and whether chance explains it | Exact tests, power check | none |
| 94 | [model-drift](model-drift) | Notices when the data going into a model no longer looks like the data it learned from | Stability index with its own noise | none |
| 95 | [synthetic-data](synthetic-data) | Makes a table that behaves like the real one and holds none of its people, and measures both | Gaussian copula, leak test | none |
| 96 | [privacy-request-desk](privacy-request-desk) | Answers requests for personal data, finds everything about one person and nothing about the others | Linked records, redaction, deadlines | language |

### Languages and localisation

| # | Demo | What it does | How | Model |
| --- | --- | --- | --- | --- |
| 47 | [diacritics-restore](diacritics-restore) | Puts the accents back on Vietnamese typed without them | n-gram language model, Viterbi | none |
| 48 | [vn-amounts](vn-amounts) | Reads "2tr5", "500k", "1 tỷ 2" and writes amounts in words for invoices | Rule-based parsing | none |
| 49 | [address-normalizer](address-normalizer) | Cleans addresses and maps the 63 old provinces to the 34 new ones | Parsing, lookup | none |
| 50 | [glossary-translate](glossary-translate) | Translates with the company glossary enforced and numbers preserved | Generation, term check | language |
| 97 | [language-router](language-router) | Recognises 35 languages in short messages and sends each one to the desk that speaks it | Letter sequences, Naive Bayes | none |
| 98 | [multilingual-search](multilingual-search) | Finds the right help article for questions in any language without translating anything | Embeddings with a distance limit | embedding |
| 99 | [localisation-check](localisation-check) | Finds lost placeholders, missing plural forms and other breakage in translated interface texts | CLDR plural rules, placeholder check | none |
| 100 | [intl-formats](intl-formats) | Reads dates and amounts as 26 countries write them, and asks when a text can mean two things | Rule-based parsing | none |

## The shared core

[`czai`](czai) holds what the demos share:
- one model interface, with Claude, Ollama and scripted answers for tests;
- a tool-calling loop where code checks every call before it runs;
- a JSON-schema check for model output;
- BM25 and TF-IDF search, and embeddings from a local model for search across languages;
- text helpers: accent folding, sentences, quotes, and numbers in Vietnamese and English formats;
- statistics (tests, quantiles, least squares), small machine-learning pieces (Naive Bayes, logistic regression,
  k-means, a seeded random generator) and dates;
- a writer for grey-scale PNG pictures, for the demos that draw what a vision model reads.

Each demo shows the whole loop without a framework.

Code is MIT-licensed. See [LICENSE](../LICENSE).

---

# Giải pháp AI: 100 dự án mẫu bằng Rust

Những chương trình nhỏ, chạy được, cho thấy AI giúp được gì cho doanh nghiệp và làm sao để tin cậy được: đọc hợp đồng
và hoá đơn, trả lời từ tài liệu có trích nguồn, dự báo, kiểm tra hoá đơn điện tử theo chuẩn châu Âu, lập tuyến giao
hàng, thử tấn công trợ lý chat, tìm đúng trang trợ giúp bằng bất cứ thứ tiếng nào. Năm mươi dự án đầu xuất phát từ công
việc ở Việt Nam, hiểu tiếng Việt và lịch nghỉ Tết; từ số 51 trở đi dành cho doanh nghiệp ở mọi nước. Mô hình đề xuất, mã
nguồn quyết định: mọi con số, số tiền và ngày tháng được kiểm tra bằng mã. 55 dự án không cần mô hình nào. Các dự án
còn lại chạy với Claude hoặc mô hình tại máy qua Ollama. Kiểm thử (`cargo test --workspace`) không cần mạng. Con số nào
cũng đo bằng lệnh trong thư mục của dự án; chỗ nào đối chiếu với một chương trình khác thì có sẵn script `compare.py`.
Không dùng dữ liệu khách hàng.
