# Colour Pour · Rót Màu

<img src="../../../posters/en/colour-pour.webp" width="270" alt="Colour Pour on a phone screen">

Pour drinks from tube to tube until each holds one colour. A solver has finished every level first, and the hint button leads you back from a dead end.

Rót nước giữa các ống đến khi mỗi ống chỉ còn một màu. Màn nào cũng đã được máy giải trước, và nút gợi ý đưa bạn ra khỏi thế bí.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=colour-pour` (add `&lang=vi` for Vietnamese).

## How to play

- Tap a tube, then the tube to pour into.
- Sort the drinks: one colour per tube.

## How it is built

Each level is mixed at random and kept only when a best-first search finds a way to sort it. The same search runs behind the hint button: from a dead end it points to the last position that can still be solved. Each colour also carries its own sign, so colour is not the only clue.

## What the tests show

- The tests solved all 60 levels in 10 to 30 pours and played each solution back until every tube held one colour.

## In a full version

More tubes and special bottles, daily levels, and difficulty steps measured by how many players finish each one.

## Similar open-source projects

- [sidhant947/water-sort](https://github.com/sidhant947/water-sort)
- [kuking/WaterSortPuzzleSolver](https://github.com/kuking/WaterSortPuzzleSolver)

No code or art was copied from them.
