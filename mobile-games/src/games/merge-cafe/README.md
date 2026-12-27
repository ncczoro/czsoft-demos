# Merge Café · Quán Cà Phê Ghép Món

<img src="../../../posters/en/merge-cafe.webp" width="270" alt="Merge Café on a phone screen">

Run a small café: tap the machines, drag two of a kind together and serve the guests. The beans for the day always cover the orders.

Mở một quán nhỏ: chạm vào máy, kéo hai món giống nhau vào nhau rồi phục vụ khách. Lượng hạt mỗi ngày luôn đủ cho mọi đơn.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=merge-cafe` (add `&lang=vi` for Vietnamese).

## How to play

- Tap a machine, then drag two of a kind together.
- Tap a guest when their order is ready.

## How it is built

Two machines start two chains, from beans to a sundae and from dough to a celebration cake. The game knows how many first items each order is made of, and hands out enough beans for the whole day before it opens. The day ends early only when no order can be filled any more.

## What the tests show

- The tests worked 1,000 days (days 1 to 40, 25 times each) and served every guest.

## In a full version

Rooms to decorate, more machines, daily orders, and events that follow the menu of the season.

## Similar open-source projects

- [gabrielecirulli/2048](https://github.com/gabrielecirulli/2048)

No code or art was copied from them.
