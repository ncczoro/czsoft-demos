# Orchard Drop · Thả Trái Cây

<img src="../../../posters/en/orchard-drop.webp" width="270" alt="Orchard Drop on a phone screen">

Drop fruit into the basket. Two equal ones become the next size, from blueberry to watermelon, and chains do the rest. Stay below the line.

Thả trái cây vào giỏ. Hai quả giống nhau nhập thành quả lớn hơn, từ việt quất đến dưa hấu, rồi kéo theo cả chuỗi. Đừng để tràn vạch.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=orchard-drop` (add `&lang=vi` for Vietnamese).

## How to play

- Slide to aim, let go to drop.
- Two equal fruits become a bigger one. Stay below the line.

## How it is built

The physics is written for this one game: round fruit, a basket, gravity and friction, solved in fixed steps of a sixtieth of a second. The same drops always give the same result, whatever the phone's speed, so a score can be replayed and checked.

## What the tests show

- The same 40 drops gave exactly the same game twice.
- Fruit came to rest inside the basket without sinking into each other.
- A player who drops fruit without looking lasts 28 drops, so aiming matters.

## In a full version

A leaderboard that replays each game before it accepts a score, seasonal fruit, and a mode with a fixed order of fruit for contests.

## Similar open-source projects

- [demouth/suika-game-go](https://github.com/demouth/suika-game-go)
- [liabru/matter-js](https://github.com/liabru/matter-js)

No code or art was copied from them.
