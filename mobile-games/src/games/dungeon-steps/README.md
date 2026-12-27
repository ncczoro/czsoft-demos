# Dungeon Steps · Hầm Ngục Từng Bước

<img src="../../../posters/en/dungeon-steps.webp" width="270" alt="Dungeon Steps on a phone screen">

Ten floors down through rooms that are new in every game. Monsters move only when you do, so you can think, or put the phone away.

Mười tầng hầm với những căn phòng mới trong mỗi ván. Quái chỉ đi khi bạn đi, nên cứ thong thả suy nghĩ, hoặc cất điện thoại đi.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=dungeon-steps` (add `&lang=vi` for Vietnamese).

## How to play

- Swipe to take a step, or tap where you want to go. Bump into a monster to hit it.
- Monsters move only when you do. Tap yourself to wait.
- Take the stairs ten floors down to win.

## How it is built

Each floor is six rooms joined by doors. Pillars are placed only where they cut nothing off, and nobody waits for you in the first room. Heavy monsters show that they are about to strike, so a careful player can step aside. Walking stops by itself when there is something to think about.

## What the tests show

- On 3,000 generated floors, every room, item and staircase could be reached.
- A simple hero won 135 of 200 runs and came 8.8 floors deep on average.

## In a full version

Classes and equipment, a dungeon of the day, more floors with their own rules, and saved games.

## Similar open-source projects

- [ondras/rot.js](https://github.com/ondras/rot.js)
- [00-Evan/shattered-pixel-dungeon](https://github.com/00-Evan/shattered-pixel-dungeon)

No code or art was copied from them.
