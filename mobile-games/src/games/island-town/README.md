# Island Town · Thị Trấn Trên Đảo

<img src="../../../posters/en/island-town.webp" width="270" alt="Island Town on a phone screen">

Place twenty buildings on a small island. Homes like parks and dislike mills: every square shows what a building would earn there.

Đặt hai mươi công trình trên một hòn đảo nhỏ. Nhà thích công viên và ghét cối xay: mỗi ô đều cho biết đặt ở đó được bao nhiêu điểm.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=island-town` (add `&lang=vi` for Vietnamese).

## How to play

- Pick a building, then a square. The number shows what it earns there.
- Each one likes some neighbours and dislikes others. Reach the target in 20 buildings.

## How it is built

A new island grows from the middle, so it is always one piece of land. A helper then plays it, always taking the best square, and the target is set at 90 per cent of its score. So the goal fits each island: hard for guessing, within reach for anyone who reads the numbers.

## What the tests show

- Taking the best square each time reached the target on 300 of 300 islands; placing at random reached it on none.

## In a full version

Rivers, bridges and seasons, buildings that change over time, and islands shaped like real places.

## Similar open-source projects

- [citybound/citybound](https://github.com/citybound/citybound)

No code or art was copied from them.
