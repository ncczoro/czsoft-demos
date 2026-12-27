# Mini Golf · Golf Tí Hon

<img src="../../../posters/en/mini-golf.webp" width="270" alt="Mini Golf on a phone screen">

Pull back and let go like a slingshot, or tap where the ball should stop. Nine holes with sand, ponds, slopes and turning bars.

Kéo lùi rồi thả như bắn ná, hoặc chạm vào nơi bóng nên dừng. Chín hố có cát, hồ nước, dốc và thanh quay.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=mini-golf` (add `&lang=vi` for Vietnamese).

## How to play

- Pull back anywhere and let go, like a slingshot.
- Or tap the spot where the ball should stop, then Hit.
- Nine holes. Fewer strokes are better.

## How it is built

The ball rolls on simple, exact rules: friction, walls, a pull on slopes, and moving bars that pass on their speed. Because the game knows how far each stroke rolls, you can also tap the spot where the ball should stop, which helps anyone who finds dragging hard. A ball in the water goes back to where it was hit.

## What the tests show

- The best strokes found by search add up to 13 for the nine holes; par is 25.
- The ball never left the course, wherever it was hit.

## In a full version

More courses, an editor for holes, turns for up to four players, and a ranking per course.

## Similar open-source projects

- [swapnilrane24/Mini-Golf](https://github.com/swapnilrane24/Mini-Golf)
- [erincatto/box2d](https://github.com/erincatto/box2d)

No code or art was copied from them.
