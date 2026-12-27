# Tile Trio · Gom Bộ Ba

<img src="../../../posters/en/tile-trio.webp" width="270" alt="Tile Trio on a phone screen">

Take tiles from a layered pile. Three alike leave the tray, and it holds only seven. Every table is dealt so that it can be cleared.

Lấy thẻ từ chồng nhiều lớp. Ba thẻ giống nhau sẽ rời khay, mà khay chỉ có bảy ô. Bàn nào cũng được chia sao cho dọn sạch được.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=tile-trio` (add `&lang=vi` for Vietnamese).

## How to play

- Tap tiles that nothing covers.
- Three alike leave the tray. If all seven places fill up, you lose.

## How it is built

The dealer clears the table first, in a random order that is allowed, and hands out pictures so that only a few trios are open at a time. Taking the tiles in that order never fills the tray. A search that has not seen the order then looks for its own way, as a second check.

## What the tests show

- Forty tables of 24 to 84 tiles were cleared without filling the tray.

## In a full version

A shuffle and an extra tray place as rewards, hand-made shapes, daily tables, and a look at where players give up.

## Similar open-source projects

- [ffalt/mah](https://github.com/ffalt/mah)

No code or art was copied from them.
