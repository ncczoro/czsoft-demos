# Stack Tower · Xây Tháp Cao

<img src="../../../posters/en/stack-tower.webp" width="270" alt="Stack Tower on a phone screen">

Tap to drop each floor on the one below. What hangs over falls off. Three perfect drops in a row win some width back.

Chạm để thả từng tầng lên tầng dưới. Phần thừa sẽ rơi mất. Ba lần chuẩn liên tiếp thì tầng rộng trở lại.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=stack-tower` (add `&lang=vi` for Vietnamese).

## How to play

- Tap to drop each floor on the one below.
- What hangs over falls off. Three perfect drops in a row build it back.

## How it is built

The cut is exact: the new floor is precisely the part that overlaps, so skill shows after a few floors. A drop within a hair of perfect snaps into place, and every third in a row grows the floor again. The sky goes from afternoon to night as the tower rises.

## What the tests show

- Tapping at random builds 2.6 floors on average (200 towers), so height comes from timing, not from luck.

## In a full version

Skylines of real cities, a leaderboard, and special floors that change how the crane moves.

## Similar open-source projects

- [iamkun/tower_game](https://github.com/iamkun/tower_game)

No code or art was copied from them.
