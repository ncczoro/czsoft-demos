# Penalty Kick · Sút Luân Lưu

<img src="../../../posters/en/penalty-kick.webp" width="270" alt="Penalty Kick on a phone screen">

Five kicks each. The keeper remembers where you like to shoot, so mix your corners, and watch how the kicker leans before you dive.

Mỗi bên năm quả. Thủ môn nhớ chỗ bạn hay sút nên hãy đổi góc, và nhìn người sút nghiêng về đâu trước khi bay người.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=penalty-kick` (add `&lang=vi` for Vietnamese).

## How to play

- Tap a spot in the goal, then tap again when the ring is smallest.
- Then keep goal: watch which way the kicker leans and tap where to dive.
- Five kicks each. The keeper remembers where you shoot.

## How it is built

The keeper weighs your earlier kicks, recent ones more, and dives where you are likely to shoot. When you keep goal, the kicker leans to a side in the run-up. On easy the lean is usually honest, on hard far less so. The match stops when one side cannot catch up, and a draw goes on until somebody leads.

## What the tests show

- Mixing corners scores 83% of kicks against the easy keeper and always using the same one 70%; against the hard keeper it is 79% and 54%.
- A careful player wins 85% of matches on easy and 61% on hard.

## In a full version

Teams and tournaments, a shoot-out between two phones, and rankings by club or city.
