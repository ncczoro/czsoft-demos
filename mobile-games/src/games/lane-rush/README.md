# Lane Rush · Lách Làn

<img src="../../../posters/en/lane-rush.webp" width="270" alt="Lane Rush on a phone screen">

Swipe between three lanes, pick up coins and dodge what is on the road. It keeps getting faster, but one lane is always open.

Vuốt để đổi giữa ba làn, nhặt xu và tránh vật cản. Xe chạy mỗi lúc một nhanh, nhưng luôn có một làn trống.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=lane-rush` (add `&lang=vi` for Vietnamese).

## How to play

- Swipe, or tap a side, to change lanes.
- Collect coins and do not hit anything.

## How it is built

The game plans an open lane first and puts cars and barriers around it. From one row to the next that lane moves by one at most, with room to change at the current speed and still react. The lane you have just left stays free too, so a late swipe does not end in a crash.

## What the tests show

- A rider who follows the open lane went 100,000 units on each of 8 roads without a crash.

## In a full version

Missions, riders and districts to unlock, and weekly roads that are the same for everybody.

## Similar open-source projects

- [jakesgordon/javascript-racer](https://github.com/jakesgordon/javascript-racer)
- [wayou/t-rex-runner](https://github.com/wayou/t-rex-runner)

No code or art was copied from them.
