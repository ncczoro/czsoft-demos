# Garden Pipes · Nối Ống Tưới Vườn

<img src="../../../posters/en/garden-pipes.webp" width="270" alt="Garden Pipes on a phone screen">

Tap pipes to turn them until water reaches every bed and all the flowers open. Each level shows the fewest turns it needs.

Chạm để xoay ống đến khi nước tới mọi luống và hoa nở hết. Mỗi màn cho biết số lần xoay ít nhất cần dùng.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=garden-pipes` (add `&lang=vi` for Vietnamese).

## How to play

- Tap a pipe to turn it.
- Join them all to the tap, and every flower opens.

## How it is built

A tree of pipes grows over the whole garden, mostly from the newest end, which gives long winding lines with a few branches. Then every piece is turned at random. Water flows only where two pipes open towards each other, and flowers open as it arrives.

## What the tests show

- Forty levels were solved in exactly the number of turns the game shows, from 20 to 120.

## In a full version

Hexagon boards, one-way valves, a timer mode, and levels that grow with the player.

## Similar open-source projects

- [gereleth/hexapipes](https://github.com/gereleth/hexapipes)
- [chrisboyle/sgtpuzzles](https://github.com/chrisboyle/sgtpuzzles)

No code or art was copied from them.
