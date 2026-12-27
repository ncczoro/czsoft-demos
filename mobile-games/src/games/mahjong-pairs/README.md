# Mahjong Pairs · Mạt Chược Tìm Cặp

<img src="../../../posters/en/mahjong-pairs.webp" width="270" alt="Mahjong Pairs on a phone screen">

Take away matching tiles two by two. A tile is free when nothing lies on it and one side is open. Every board can be cleared.

Lấy đi từng cặp quân giống nhau. Quân được lấy khi không bị đè và còn trống một bên. Bàn nào cũng dọn sạch được.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=mahjong-pairs` (add `&lang=vi` for Vietnamese).

## How to play

- Tap two tiles with the same picture to take them away.
- A tile is free when nothing lies on it and its left or right side is open.
- Every board can be cleared.

## How it is built

Faces are given out by taking the board apart: two free tiles at a time get the same picture, so the order in which they left is a way to clear it. A new deal in the middle of a game works the same way with the tiles that remain. Tiles that cannot be taken yet stand in the shade.

## What the tests show

- 300 of 300 deals were cleared in their own order, and so were 28 new deals made in the middle of a game.

## In a full version

More layouts and tile sets, very large tiles, a daily board, and a relaxed mode without a clock.

## Similar open-source projects

- [ffalt/mah](https://github.com/ffalt/mah)

No code or art was copied from them.
