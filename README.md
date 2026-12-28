# CZsoft demos

Small, working projects that show how [CZsoft](https://czsoft.fyi) builds software. Each folder stands alone,
with its own README, tests and dependencies.

| Demo | What it does | Status |
| --- | --- | --- |
| [einvoice-reader](einvoice-reader) | Reads Vietnamese e-invoice XML in the browser, checks the arithmetic, exports CSV | Ready |
| [policy-assistant](policy-assistant) | Answers questions from a company handbook with local open models, citing its sources | Ready |
| [vietqr-pay](vietqr-pay) | A payment page that makes a VietQR code for each order, and checks codes against the shop's account | Ready |
| [qr-menu](qr-menu) | Order from the table by QR code; the kitchen screen updates live | Ready |
| [booking](booking) | Appointment booking for a clinic: free slots, no double booking, a calendar invite | Ready |
| [product-search](product-search) | Shop search that copes with missing accents, typos and plain descriptions, with a local model | Ready |
| [support-agent](support-agent) | A support agent that looks up, cancels and refunds orders with tools; code enforces the rules and staff approve refunds | Ready |
| [contract-review](contract-review) | Reads a contract, extracts 13 terms with their source sentences, and checks them against a company checklist | Ready |
| [receipt-reader](receipt-reader) | Reads a photo of a shop receipt with a local vision model; code checks that the numbers add up and sends any that do not to a person | Ready |
| [field-app](field-app) | A phone app for inspections that works offline: answers saved on the phone, an outbox that sends in order and never twice (Expo) | Ready |
| [loyalty-app](loyalty-app) | A member card app: a QR code that changes every 30 seconds, points by tier that expire oldest first, rewards (Expo) | Ready |
| [delivery-app](delivery-app) | A driver's route app: a short stop order on a map, signature and cash on delivery, works offline (Expo) | Ready |
| [ai-solutions](ai-solutions) | 100 AI demos in Rust for companies in any country: documents, search, customer service, sales, operations, finance, global trade and tax, HR, software teams, energy, agents, AI safety and languages | Ready |
| [mobile-games](mobile-games) | 50 small games for phones in TypeScript, each under 20 KB with its engine: puzzles, logic, words, arcade, action, strategy, old board games, cards, sport and rhythm | Ready |

## Rules for every demo

- **Synthetic data only.** Companies are invented and marked "DỮ LIỆU MẪU" (sample data); tax codes are
  `000000000x`. Nothing here comes from a client. Some `ai-solutions` are also checked against public or official
  collections; their READMEs say where to get them, no copy is kept here.
- **Runs from the README** on a clean machine with Node 24 (Rust 1.88 for `ai-solutions`), and its tests pass.
- **Claims are measured.** Any number quoted about a demo comes from a script in its folder.

Every push and pull request runs each demo's checks and tests on GitHub Actions
([`.github/workflows/test.yml`](.github/workflows/test.yml)). Code is MIT-licensed. See [LICENSE](LICENSE).

---

# Dự án mẫu của CZsoft

Các dự án nhỏ, chạy được, cho thấy cách [CZsoft](https://czsoft.fyi) xây dựng phần mềm. Mỗi thư mục độc lập, có
README, kiểm thử và thư viện riêng. Chỉ dùng dữ liệu tổng hợp: các công ty là giả định, có ghi "DỮ LIỆU MẪU", và
mã số thuế có dạng `000000000x`.

Thư mục [ai-solutions](ai-solutions) có 100 dự án mẫu về AI viết bằng Rust, cho doanh nghiệp ở bất kỳ nước nào, mỗi dự án có
README riêng.

Thư mục [mobile-games](mobile-games) có 50 trò chơi nhỏ cho điện thoại, bằng tiếng Việt và tiếng Anh, mỗi trò có
README riêng.
