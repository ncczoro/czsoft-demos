# Sky Hopper · Diều Vượt Tre

<img src="../../../posters/en/sky-hopper.webp" width="270" alt="Sky Hopper on a phone screen">

Tap to lift the kite and fly it through the gaps in the bamboo. The course is endless and random, but every gate can be reached.

Chạm để nâng cánh diều bay qua các khe tre. Đường bay ngẫu nhiên và không có điểm cuối, nhưng khe nào cũng bay tới được.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=sky-hopper` (add `&lang=vi` for Vietnamese).

## How to play

- Tap to lift the kite.
- Fly it through the bamboo without touching.

## How it is built

The game knows how fast the kite climbs and falls. It never places the next gap further up or down than the kite can travel on the way there, with a third of the time to spare. The gaps get narrower as you go, but a crash is always the player's own.

## What the tests show

- One simple rule flew 12 courses of 150 gates each without a crash, so every gate can be passed.

## In a full version

A course of the day that is the same for everyone, kites to unlock, and a leaderboard with replays.

## Similar open-source projects

- [nebez/floppybird](https://github.com/nebez/floppybird)

No code or art was copied from them.
