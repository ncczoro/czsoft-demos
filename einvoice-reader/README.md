# E-invoice reader · Đọc hoá đơn điện tử

Reads Vietnamese e-invoice XML files in the browser, shows their data, checks the arithmetic and exports CSV.
Nothing is uploaded: files are read on your own computer.

Đọc tệp XML hoá đơn điện tử Việt Nam ngay trong trình duyệt, hiển thị dữ liệu, kiểm tra số học và xuất CSV. Không
tệp nào được tải lên.

## Why

Vietnamese e-invoices are structured XML (Decree 123/2020/NĐ-CP, amended by Decree 70/2025/NĐ-CP; tag structure
in Decision 1450/QĐ-TCT, amended by Decision 1510/QĐ-TCT). Reading them needs a parser, not OCR or AI.

## Run it

Node 24 or later.

```sh
npm install
npm run dev        # http://localhost:5173, then "Use sample invoices"
npm test           # 14 tests
npm run build      # static site in dist/, works from any path
npm run bench      # parse-and-check speed
```

## What it checks

| Check | Finding |
| --- | --- |
| Each line: quantity × unit price = amount (±1 VND) | `line-amount` |
| Lines per tax rate add up to the rate summary; trade-discount lines (TChat 3) subtract | `rate-amount` |
| Tax per rate = amount × rate (±1 VND); `KCT` and `KKKNT` carry no VAT | `rate-tax` |
| Totals before tax, tax, and total payable | `total-before-tax`, `total-tax`, `total` |
| Required fields: symbol, number, date, seller tax code and name | `missing-field` |
| A seller signature element is present | `unsigned` (a note) |
| Same seller tax code, form, symbol and number read twice | `duplicate` |

**Not checked:** the digital signature itself (certificate chain and signature value), the tax authority code,
invoice-level trade discounts (`TTCKTMai`, reported as a note), adjustment and replacement invoices. This is a
demo, not accounting software.

## Sample invoices

`public/samples/` holds five synthetic invoices made by `npm run samples` (`scripts/make-samples.ts`):

| File | What it shows |
| --- | --- |
| `01-phan-mem-0000101.xml` | Correct and signed, two tax rates (8%, 10%) |
| `02-van-phong-pham-0000102.xml` | A line typed as 252,000 instead of 5 × 45,000 = 225,000; a discount line |
| `03-dao-tao-0000103.xml` | A line not subject to VAT (`KCT`); no signature |
| `04-van-chuyen-0000104.xml` | Tax total 100,000 higher than 8% of the amount |
| `05-phan-mem-0000101-ban-sao.xml` | The first invoice again, as when a supplier emails it twice |

Every company is invented and marked "DỮ LIỆU MẪU"; tax codes are `000000000x`; signatures are placeholders.

## Measured

- **No network requests** while reading a chosen file, checked in Chrome's network log (Chrome DevTools
  Protocol), 23 December 2026.
- **About 5,660 invoices a second** to parse and check in Node 24 on an Apple M2 (`npm run bench`, median of
  three runs, 23 December 2026). Browsers use their native parser.
- **6.3 KB** of JavaScript, gzipped (`npm run build`).

## Stack

TypeScript, Vite, the browser's `DOMParser`; `@xmldom/xmldom` for tests in Node; `node:test`. No runtime
dependencies.
