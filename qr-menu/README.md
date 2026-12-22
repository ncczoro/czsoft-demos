# Order by table QR code · Gọi món bằng mã QR trên bàn

Guests scan the QR code on their table, choose dishes, add a note for the kitchen and send the order. It
appears on the kitchen screen at once; the guest's phone shows when it is cooking and ready. The kitchen can
mark a dish sold out, and it disappears from every open menu.

Khách quét mã QR trên bàn, chọn món, ghi chú cho bếp và gửi. Món hiện ngay trên màn hình bếp; điện thoại của khách
thấy khi món đang làm và khi đã xong. Bếp đánh dấu hết món thì món đó biến khỏi mọi thực đơn đang mở.

## Why

Restaurants and cafés lose time taking orders by hand and carrying slips to the kitchen, and busy staff mishear
notes like "ít đá". Ordering from the table removes that step without an app to install: the camera opens a web
page.

## Run it

Node 24 or later.

```sh
npm install
npm start          # prints the addresses below
npm test           # 8 tests
npm run bench      # how fast an order reaches the kitchen screen
npm run check      # type check
```

- `http://127.0.0.1:4503/tables.html`: the QR code for each of 12 tables, ready to print. Click one to act as a
  guest at that table.
- `http://127.0.0.1:4503/kitchen.html`: the kitchen screen.

Orders are kept in `data/orders.db`; the table-key secret in `data/secret.txt` (or `TABLE_SECRET`).

## How it works

- **Each table's code carries a key**: an HMAC of the table number with a server secret. Changing `table=5`
  to `table=6` in the address gets a refusal, so nobody can order for, or read the orders of, another table.
- **Prices come from the server's menu**, never from the browser: a request that sends its own price still
  pays the menu price.
- **Live updates** use server-sent events, a plain HTTP stream that browsers reconnect by themselves. The
  kitchen hears every order; a table hears only its own orders and menu changes.
- **Orders move one step at a time**: new → cooking → ready → served. Skipping or going back is refused.
- **Checks on every order**: dishes exist and are not sold out, 1 to 20 of each, notes up to 60 characters.

## Measured

Apple M2, Node 24, 23 December 2026.

- **An order reaches the kitchen's event stream in 0.5 ms** (median of 200; 95th percentile 0.9 ms) on the same
  machine (`npm run bench`). This measures the software; in a restaurant, Wi-Fi adds its own delay.
- The guest page is **6.2 KB** of JavaScript and CSS, gzipped, with no framework: it loads quickly on a weak
  mobile signal.
- The tests cover table keys, server-side prices, sold-out dishes reaching open menus, and tables not seeing
  each other's orders (`npm test`).

## Not included

- **Login for the kitchen screen** and the tables page: a real deployment puts them behind staff sign-in.
- Payment at the table (see the VietQR demo in this repository), printing to a kitchen printer, splitting
  bills, and a POS integration.

## Sample data

The restaurant "QUÁN ĂN MẪU E (DỮ LIỆU MẪU)" and its menu are invented.

## Stack

TypeScript run directly by Node 24, `node:http`, `node:sqlite`, server-sent events, `node:test`;
[uqr](https://github.com/unjs/uqr) (MIT) for the table QR codes. The pages are plain JavaScript and CSS.
