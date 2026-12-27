# Five in a Row · Cờ Caro Năm Quân

<img src="../../../posters/en/five-in-a-row.webp" width="270" alt="Five in a Row on a phone screen">

Take turns on squared paper; five in a row wins, in any direction. Play against the computer or with a friend on the same phone.

Lần lượt đặt quân trên giấy kẻ ô; năm quân liền nhau theo hướng nào cũng thắng. Đấu với máy hoặc với bạn trên cùng một điện thoại.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=five-in-a-row` (add `&lang=vi` for Vietnamese).

## How to play

- Take turns placing a stone. Five in a row wins: across, down or slanting.

## How it is built

The board is taller than it is wide, so the squares are large enough for a thumb. It holds 188 possible rows of five, and the game keeps a running count for each, so the computer never counts the same stones twice. That is how it answers at once, even on a slow phone.

## What the tests show

- The hard computer took 93% of the points in 14 games against the easy one, and no move took it longer than 50 ms on a laptop.
- It finishes a row of four when it can and always stops one.

## In a full version

Play by message, renju rules for tournaments, stronger levels, and puzzles from real games.

## Similar open-source projects

- [hzyhhzy/KataGomo](https://github.com/hzyhhzy/KataGomo)

No code or art was copied from them.
