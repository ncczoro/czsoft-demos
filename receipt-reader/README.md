# Receipt reader · Đọc phiếu thanh toán

Take or pick a photo of a Vietnamese shop receipt. A vision model running on your own computer reads the shop, the
date, each line and the totals. Code then adds the numbers up again: every line, the subtotal, discount and VAT, the
total, the VAT rate and the date. A receipt that does not add up goes to a person, with the reason. The model runs
through [Ollama](https://ollama.com): the photo is not sent anywhere.

Chụp hoặc chọn ảnh một phiếu thanh toán. Mô hình thị giác chạy trên máy đọc tên cửa hàng, ngày, từng dòng hàng và tổng
tiền; mã cộng lại mọi con số, phiếu nào không khớp thì chuyển cho người kiểm tra kèm lý do. Ảnh không gửi ra ngoài.

## Why

Expense claims, petty cash and bookkeeping for small businesses still start with a pile of receipt photos that
someone types in. A vision model can read them, but it will sometimes misread a digit, and a wrong amount in the books
is worse than a slow one. Receipts carry their own check: the lines add up to the subtotal, and the subtotal, discount
and VAT make the total. So the model only reads, code checks, and a person sees only the receipts that fail.

## Run it

Node 24 or later, [Ollama](https://ollama.com/download), about 3.3 GB of disk space and 8 GB of memory.

```sh
ollama pull qwen3-vl:4b-instruct   # 3.3 GB
npm install
npm start          # http://127.0.0.1:4507
npm test           # 14 tests; they do not need Ollama
npm run eval       # reads the 16 tuning photos, writes eval/results-receipts.md
node scripts/eval.ts holdout   # the 10 held-out photos, writes eval/results-holdout.md
npm run receipts   # rebuilds the synthetic receipts and their photos (needs Chrome)
```

Change the model with `VISION_MODEL` and the server with `OLLAMA_HOST`. Photos you upload are scaled down to 1600
pixels on the longest side in the browser before they are sent to the local server.

## How it works

1. **The model copies; it does not interpret** (`src/receipt.ts`). It gets the photo and a JSON schema through
   Ollama's `format` option, so its answer always parses. Amounts are whole numbers of đồng. The date is copied as
   printed ("Ngày 11 tháng 12 năm 2026", "02-09-2026") and code reads it, day first. The payment lines are copied
   with their labels ("Thẻ ****2346", "Tiền khách đưa") and code decides cash, card, transfer or e-wallet. Whether VAT
   was added on top or included in the prices is worked out from the amounts, not asked.
2. **Code checks** (`check()` in `src/receipt.ts`):

   | Check | Fails when |
   | --- | --- |
   | Lines | No line could be read, or quantity × unit price is not the line amount |
   | Sum | The lines do not add up to the printed subtotal |
   | Total | Subtotal − discount (+ VAT, when added) is not the printed total |
   | VAT | A printed VAT amount matches no 5%, 8% or 10% rate |
   | Date | No date could be read, or it is after today |

   A receipt passes only when every check passes. The page shows each check and highlights the lines that failed.
3. **The page** shows the photo next to the reading, the checks and a CSV download (one row per line, with the receipt
   fields repeated, UTF-8 with a byte-order mark so Excel opens it correctly). Text that starts with `=`, `+`, `-` or
   `@` gets a leading `'`, so a spreadsheet does not run something written on a receipt as a formula.

## The receipts

`scripts/make-receipts.ts` writes 26 invented receipts in four layouts that are common in Vietnam: a minimart
thermal receipt, a cafe receipt with English labels and comma separators, a restaurant bill with a table and the total
in words, and a pharmacy receipt with VAT included. Each is an HTML page that looks like a phone photo of the receipt
on a table: always tilted, and with one or two of perspective, blur, faded print, creases, shadow and grain.
`scripts/render-receipts.ts` turns them into JPEG photos with headless Chrome. Every receipt says DỮ LIỆU MẪU.

They hold the traps real receipts have: cash handed over and change printed under the total, "Giờ vào" and "Giờ ra"
on restaurant bills, VAT added on some and included in others, discounts as a percentage or an amount, the total
again in words. **One receipt in each set has a deliberate arithmetic mistake**, as a cashier might make, that the
checks must flag even when it is read perfectly.

**The 10 held-out receipts use shops, items and cashiers the 16 tuning receipts never use.** They share the four
layouts, so they test new content and new photo damage, not new receipt designs.

## Measured

Apple M2 with 16 GB of memory, Ollama 0.40.25, qwen3-vl:4b-instruct at temperature 0, Node 24.24.0, 23 December
2026 (UTC). Ten fields per receipt (shop, number, date, time, payment, subtotal, discount, VAT, VAT added or
included, total) plus every item line. Numbers must be exact. Shop and item names count as right when they match
ignoring accents; exact accents are counted separately.

| Run | Fields right | Item lines with the numbers right | Every number right | Names with every accent right | Flagged | Median time |
| --- | --- | --- | --- | --- | --- | --- |
| `eval/receipts.json`, 16 photos, first run | 147 of 160 | 71 of 71 | 12 of 16 | — | 5: the printed mistake and the 4 wrong readings | 19.3 s |
| `eval/receipts.json`, after tuning | 159 of 160 | 71 of 71 | 16 of 16 | 72 of 87 | 1: the printed mistake | 14.5 s |
| `eval/holdout.json`, 10 photos, new shops and items, **run once** | 100 of 100 | 36 of 36 | 10 of 10 | 40 of 46 | 1: the printed mistake | 18.5 s |

- **Both sets were committed before any reading code** (see the commit history). The held-out run is in
  `eval/results-holdout.md`, with every answer in `eval/answers-holdout.json`. Nothing was changed after it.
- **No false alarms:** no correct reading of a correct receipt was flagged, in any run. **The printed mistakes were
  caught:** a subtotal 10,000 đồng above the sum of the lines (tuning) and a total 9,000 đồng short (held out).
- **The first run showed the model reads well and interprets badly.** Every item line was right, but it said "cash"
  for receipts paid by card or e-wallet (6 times), got VAT added or included the wrong way round (4), computed a total
  of its own once (66,000 printed, 81,143 returned), and misread two dates (02-09-2026 as 9 February; "Ngày 11 tháng
  12" as 11 November). All 4
  receipts with a wrong number were flagged by the checks. Tuning moved the interpreting into code, in three more runs
  (`eval/results-receipts-2.md`, `-3.md`):
  - the date is copied as printed and code reads it day first, with or without "Ngày";
  - the payment lines are copied with their labels and code maps them; when nothing is found it says "unknown"
    instead of guessing (one pharmacy receipt in tuning still comes back unknown);
  - whether VAT was added is worked out from the amounts.
  One change made things worse and was undone: asking for amounts as printed strings ("1.233.360") instead of
  numbers made the model leave the subtotal empty on every receipt.
- **Names are the weak spot.** The model drops or changes accents on small print: "Gạc vớ trừng" for "Gạc vô
  trùng", "Com tráng" for "Cơm trắng", and in the held-out set "PHỞ CŨ" (noodle soup) for "PHỐ CŨ" (old street) and
  "Nước ràu chén" for "Nước rửa chén". No check can catch a wrong name, so names are for a person to read, not for
  matching against a supplier list without fuzzy matching.
- **About 15 to 20 seconds per photo** on the M2, most of it reading the image. A server GPU is several times faster.
- **Nothing leaves the machine.** The page talks only to its own server (Chrome's network log); the server talks only
  to Ollama on `127.0.0.1`.

## Limits

- 26 generated photos are a test of the method, not of real receipts. Real photos have glare, cut-off edges,
  handwriting, thermal print that has faded to nothing and layouts not seen here. A real deployment needs a few hundred
  of the business's own receipts, typed in by a person once, as the test set.
- The checks catch a misread number only when it breaks the arithmetic. A misread digit that also appears in the
  total, or a wrong date that is still in the past, passes. Names are not checked at all.
- One photo at a time, no PDF, no e-invoices (see `einvoice-reader` for those), no link to an accounting system. The
  server listens only on `127.0.0.1` and is not hardened for the internet.

## Stack

TypeScript run directly by Node 24, `node:http`, `node:test`, Ollama structured outputs with qwen3-vl:4b-instruct
(Apache 2.0). Plain JavaScript and CSS in the browser, no build step. No runtime dependencies.
