# Arrow Away · Gỡ Mũi Tên

<img src="../../../posters/en/arrow-away.webp" width="270" alt="Arrow Away on a phone screen">

Tap arrows to send them off the board, as long as nothing is in the way. The levels are built backwards, so no order of play can get stuck.

Chạm để mũi tên bay khỏi bảng, miễn là phía trước không vướng gì. Các màn được dựng ngược từ cuối nên đi theo thứ tự nào cũng không bị kẹt.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=arrow-away` (add `&lang=vi` for Vietnamese).

## How to play

- Tap an arrow to send it off the board.
- It needs a clear road ahead. Three bumps end the level.

## How it is built

A level grows from the last arrow to the first: each new one must have a clear road past all that are already there. Taking an arrow away never blocks another, which is why dead ends cannot happen. The challenge is to look before you tap, because three bumps end the level.

## What the tests show

- Forty levels of 9 to 32 arrows were cleared by taking any free arrow, without a single bump.

## In a full version

Larger boards that zoom, new shapes such as hearts and letters, daily levels, and a colour-blind check of every theme.

## Similar open-source projects

- [sidhant947/ArrowEscape](https://github.com/sidhant947/ArrowEscape)
- [robmat/arrows_game](https://github.com/robmat/arrows_game)

No code or art was copied from them.
