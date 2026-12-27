# Block Garden · Vườn Xếp Khối

<img src="../../../posters/en/block-garden.webp" width="270" alt="Block Garden on a phone screen">

Drag the pieces onto the garden bed and fill rows and columns. Every hand of three is checked before it is dealt, so a round ends through choices, not bad luck.

Kéo các khối vào luống đất, lấp đầy hàng và cột. Mỗi lượt ba khối đều được kiểm tra trước khi phát, nên thua là do cách đi chứ không do xui.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=block-garden` (add `&lang=vi` for Vietnamese).

## How to play

- Drag the pieces onto the bed.
- Fill a row or a column to clear it.

## How it is built

Before dealing, a small search tries the three pieces in every order and counts the lines they would clear on the way. Only a hand that can be placed in full is dealt. Two lines at once are worth more than two single lines, and a streak of clears more again.

## What the tests show

- The tests dealt 1,462 hands in 60 full games, and every one could be placed in full.

## In a full version

A daily board that is the same for everyone, saved rounds, themes, and a difficulty curve tuned on real play.

## Similar open-source projects

- [LonamiWebs/Klooni1010](https://github.com/LonamiWebs/Klooni1010)

No code or art was copied from them.
