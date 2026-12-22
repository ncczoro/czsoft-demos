# VietQR payment page · Thanh toán bằng mã VietQR

A payment page that makes a VietQR code for each order, with the exact amount and a transfer note the shop can
match to the order. A checker reads a QR image or its text and says whether it pays the shop's own account, so
staff can spot a code pasted over the shop's. Everything runs in the browser.

Trang thanh toán tạo mã VietQR cho từng đơn hàng, đúng số tiền và nội dung để đối soát. Công cụ kiểm tra đọc ảnh
mã QR và cho biết mã có chuyển tiền vào đúng tài khoản của cửa hàng không, để phát hiện mã bị dán đè.

## Why

Customers in Vietnam pay small shops by scanning a VietQR code with their banking app. A code made for each
order fills in the amount and the order number, so the shop does not have to match transfers by hand. Fraudsters
also print their own codes and stick them over a shop's; a check that the code pays the right account catches
that.

## Run it

Node 24 or later.

```sh
npm install
npm run dev        # http://localhost:5173
npm test           # 10 tests
npm run build      # static site in dist/, works from any path
npm run bench      # 1,000 random orders: make, draw, scan, check
npm run samples    # rewrites the four sample QR images in public/samples
```

## What it does

- Makes a VietQR code (NAPAS 247 transfer to an account, EMVCo format) for any of 59 banks, an amount up to
  13 digits and a transfer note. The note loses its accents and is cut to 25 characters, as banks require, and
  the page shows exactly what goes into the code.
- Refuses bad input before making a code: an unknown bank, an account number with spaces, a zero or fractional
  amount, an empty note.
- Checks a code from an image or pasted text against the shop's account and the order:

| Finding | Meaning |
| --- | --- |
| `other-account` | The code pays a different account: likely pasted over the shop's code |
| `checksum` | The code was edited by hand: its CRC no longer matches. What it now claims is still shown |
| `amount` | The amount differs from the order |
| `no-amount` (warning) | A static code: the customer types the amount and may get it wrong |
| `note` (warning) | The transfer note lacks the order number, so the payment is hard to match |
| `not-vietqr`, `unreadable` | Another kind of code, or not a payment code at all |

**Not done:** confirming that money arrived. That needs the bank's notification (an API or a statement), which
differs by bank. Use it with a webhook from your bank or payment provider.

## Sample data

The shop "CỬA HÀNG MẪU C (DỮ LIỆU MẪU)" and its order are invented. Account numbers are `0000000000` and
`9999999999`: **do not transfer money to these codes.** `public/samples/` holds four codes made by
`npm run samples`: the shop's own, one pasted over it, one edited by hand, and one without an amount.

## Measured

Apple M2, Node 24, 23 December 2026.

- **1,000 of 1,000** random orders (every bank, amounts of 1 to 13 digits, Vietnamese notes) were drawn as QR
  images, scanned back with jsQR and passed the check: about **4.6 ms** per code (`npm run bench`).
- Our own CRC-16 agrees with the library's on every bank at four amounts (236 codes), and the library's
  published example is reproduced exactly (`npm test`).
- **20.5 KB** of JavaScript, gzipped, for the payment page. The QR reader (47 KB) loads only when a code is
  checked (`npm run build`).
- No requests leave the page's own server (Chrome DevTools network log).

## Stack

TypeScript, Vite, [vietnam-qr-pay](https://github.com/xuannghia/vietnam-qr-pay) (MIT) for the VietQR format and
bank list, [uqr](https://github.com/unjs/uqr) (MIT) to draw codes, [jsQR](https://github.com/cozmo/jsQR)
(Apache-2.0) to read them. `node:test`.
