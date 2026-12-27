# Brick Light · Gạch Ánh Sáng

<img src="../../../posters/en/brick-light.webp" width="270" alt="Brick Light on a phone screen">

Slide the bar and break every brick. Where the ball meets the bar decides where it goes. Twelve levels, then the same ones with tougher bricks.

Trượt thanh đỡ và phá hết gạch. Bóng chạm vào đâu trên thanh thì bay theo hướng đó. Mười hai màn, rồi lặp lại với gạch cứng hơn.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=brick-light` (add `&lang=vi` for Vietnamese).

## How to play

- Slide to move, lift to send the ball.
- Break every brick. The edge of the bar sends the ball off at an angle.

## How it is built

The ball moves in small steps, so even a fast one cannot pass through a brick. When it flies almost level it is tipped a little, or it would bounce between the walls for ever. The bar moves with your finger, not to it, so a finger never hides it.

## What the tests show

- All 12 levels were cleared without losing a ball, in 32 to 240 seconds each, just by keeping the bar under it.

## In a full version

Falling extras such as a wider bar or a second ball, hand-made levels, and vibration on phones that allow it.

## Similar open-source projects

- [end3r/Gamedev-Canvas-workshop](https://github.com/end3r/Gamedev-Canvas-workshop)
- [jakesgordon/javascript-breakout](https://github.com/jakesgordon/javascript-breakout)

No code or art was copied from them.
