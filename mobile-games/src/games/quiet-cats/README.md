# Quiet Cats · Đừng Đánh Thức Mèo

<img src="../../../posters/en/quiet-cats.webp" width="270" alt="Quiet Cats on a phone screen">

Lift the cushions without waking the cats. It plays like minesweeper, but no board ever comes down to a guess, wherever you tap first.

Nhấc các tấm đệm mà không làm mèo thức giấc. Cách chơi giống dò mìn, nhưng không bàn nào phải đoán mò, dù bạn chạm vào đâu trước.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=quiet-cats` (add `&lang=vi` for Vietnamese).

## How to play

- Lift the cushions, but do not wake the cats.
- A number counts the cats around it. Hold a cushion to mark a cat.

## How it is built

The cats are laid only after your first tap, so that tap is always safe. A solver then plays the board using nothing but certain moves. If it gets stuck, the cats are laid again, until it can finish. Holding a cushion marks a cat, and tapping a finished number opens the rest around it.

## What the tests show

- From any first tap, 120 boards were opened to the end by certain moves alone.

## In a full version

Bigger boards that scroll, a daily board with a shared ranking, and lessons that explain why a cushion is safe.

## Similar open-source projects

- [DavidNHill/JSMinesweeper](https://github.com/DavidNHill/JSMinesweeper)

No code or art was copied from them.
