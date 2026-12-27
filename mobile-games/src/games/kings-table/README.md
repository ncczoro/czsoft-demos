# King's Table · Bàn Cờ Nhà Vua

<img src="../../../posters/en/kings-table.webp" width="270" alt="King's Table on a phone screen">

Lead the king from his throne to a corner while eight attackers close in. An uneven game: one side escapes, the other hunts.

Đưa vua từ ngai vàng đến một góc trong khi tám quân tấn công khép vòng vây. Trò cờ không cân sức: một bên thoát, một bên săn.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=kings-table` (add `&lang=vi` for Vietnamese).

## How to play

- You guard the king. Bring him to any corner before the attackers catch him.
- Pieces slide in straight lines. Stand on both sides of a piece to take it.
- Beside his throne the king is caught only from every side.

## How it is built

This is brandubh, the small Irish form of the Norse king's table, on seven by seven squares. The two sides want different things, so the computer judges a position twice: how many moves the king is from a corner, and how tightly he is held. His own moves are tried first, because they decide most games.

## What the tests show

- The hard computer took 94% of the points in 16 games against the easy one, and no move took it longer than 50 ms on a laptop.
- Between equal computers the king won 11 of 14 games, so the defender has the easier side.

## In a full version

The larger Norse boards, play over the internet, and a balance setting drawn from many computer games.

## Similar open-source projects

- [demircancelebi/tafl](https://github.com/demircancelebi/tafl)

No code or art was copied from them.
