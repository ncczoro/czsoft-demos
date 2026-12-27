# Lantern Line · Hàng Đèn Giữ Làng

<img src="../../../posters/en/lantern-line.webp" width="270" alt="Lantern Line on a phone screen">

Place lanterns beside the path. Their light wears the shadows down before they reach the village. Upgrade, sell, and hold out for ten waves.

Đặt đèn bên lối đi. Ánh sáng làm bóng tối yếu dần trước khi tới làng. Nâng cấp, bán lại, và trụ qua mười đợt.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=lantern-line` (add `&lang=vi` for Vietnamese).

## How to play

- Tap a free square and place a lantern. Its light wears the shadows down.
- Tap a lantern to make it stronger or to sell it. Keep the village safe for ten waves.

## How it is built

A lantern always lights the shadow that has come farthest, because that one is the most urgent. Selling gives back 70 per cent, so trying a plan costs little. The tests build sensibly on every map, which shows the coins are enough, and then try without any lantern, which shows they are needed.

## What the tests show

- Sensible building won levels 1 to 9 with 5 to 10 of 10 lives left; without lanterns every level was lost in the second wave.

## In a full version

More kinds of lanterns and shadows, maps drawn by your team, endless waves, and a ranking per map.

## Similar open-source projects

- [oldj/html5-tower-defense](https://github.com/oldj/html5-tower-defense)

No code or art was copied from them.
