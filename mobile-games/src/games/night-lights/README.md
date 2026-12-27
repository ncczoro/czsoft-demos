# Night Lights · Tắt Đèn Đi Ngủ

<img src="../../../posters/en/night-lights.webp" width="270" alt="Night Lights on a phone screen">

Each tap switches a window and its neighbours. Put out every light so the house can sleep, in as few presses as the game says is possible.

Mỗi lần chạm đổi đèn một cửa sổ và các cửa sổ bên cạnh. Hãy tắt hết để cả nhà đi ngủ, với số lần chạm ít nhất mà trò chơi tính ra.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=night-lights` (add `&lang=vi` for Vietnamese).

## How to play

- A tap switches a window and its neighbours.
- Put out every light so the house can sleep.

## How it is built

Pressing twice changes nothing and order does not matter, so a house is a set of equations with only 0 and 1. Solving them gives every answer there is, and the shortest one is the number to match. The hint knows the next press from any position.

## What the tests show

- All 60 levels went dark in 3 to 12 presses.
- On small houses, trying every set of presses found nothing shorter.

## In a full version

Larger buildings, windows that switch other shapes, and a street that falls asleep as you play.

## Similar open-source projects

- [ghewgill/puzzles](https://github.com/ghewgill/puzzles)

No code or art was copied from them.
