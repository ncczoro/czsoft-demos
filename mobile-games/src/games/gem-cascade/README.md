# Gem Cascade · Thác Đá Quý

<img src="../../../posters/en/gem-cascade.webp" width="270" alt="Gem Cascade on a phone screen">

Swap neighbours to line up three or more and collect the goals before the moves run out. Four or five in a row make power gems that set each other off.

Đổi chỗ hai viên cạnh nhau để xếp ba viên trở lên và gom đủ mục tiêu trước khi hết lượt. Bốn hoặc năm viên tạo ra đá đặc biệt, có thể nổ dây chuyền.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=gem-cascade` (add `&lang=vi` for Vietnamese).

## How to play

- Swap two neighbours to line up three or more.
- Collect the gems shown at the top before the moves run out.

## How it is built

After every cascade the game checks that a move is left, and mixes the board when there is none. Runs of four, runs of five and corners leave gems that clear a row, a column or a square. Each gem has its own cut, so shape tells them apart as well as colour.

## What the tests show

- A test player that looks only one move ahead won 207 of 240 tries at levels 1 to 20, and 6 of 12 at the hardest of them.
- After every cascade the board was full, had no run left and always had a move.

## In a full version

Blockers and new goals, hand-made levels, an editor for your team, and a difficulty check with bots before each release.

## Similar open-source projects

- [daltonbr/Match3](https://github.com/daltonbr/Match3)
- [LibraStack/Match3-SDK](https://github.com/LibraStack/Match3-SDK)

No code or art was copied from them.
