# Garden Snake · Sâu Ăn Lá

<img src="../../../posters/en/garden-snake.webp" width="270" alt="Garden Snake on a phone screen">

Swipe to steer the caterpillar to the leaves and grow without biting yourself. Play inside a fence, or let it come back on the other side.

Vuốt để lái chú sâu đến chỗ lá và dài ra mà không cắn vào mình. Chơi trong hàng rào, hoặc cho sâu đi xuyên mép sang phía bên kia.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=garden-snake` (add `&lang=vi` for Vietnamese).

## How to play

- Swipe to turn the caterpillar.
- Eat leaves to grow. Do not bite yourself.

## How it is built

Two quick swipes are easy for a game to lose. This one keeps two turns waiting, so a tight corner works. The tail moves on in the same step as the head, so following your own tail is allowed. It runs a little faster with every leaf, up to a limit.

## What the tests show

- A careful test player grew to 45 cells, with the fence and without.
- Food never landed on the caterpillar, and it could never turn back into itself.

## In a full version

Gardens with walls, two players on one phone, and a mode for small children where nothing can go wrong.

## Similar open-source projects

- [patorjk/JavaScript-Snake](https://github.com/patorjk/JavaScript-Snake)

No code or art was copied from them.
