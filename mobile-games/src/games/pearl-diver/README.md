# Pearl Diver · Thợ Lặn Mò Ngọc

<img src="../../../posters/en/pearl-diver.webp" width="270" alt="Pearl Diver on a phone screen">

Dive for pearls with one tank of air. Deeper pearls are worth more, but a full bag makes you slow, and air does not wait.

Lặn tìm ngọc với một bình hơi. Ngọc càng sâu càng quý, nhưng túi đầy thì bơi chậm, mà hơi thì không chờ ai.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=pearl-diver` (add `&lang=vi` for Vietnamese).

## How to play

- Hold and drag to swim. Touch shells to take their pearls.
- Deep pearls are worth more, but a full bag is slow.
- Bring them up before the air runs out. You have three dives.

## How it is built

The whole game is one trade-off: each pearl in the bag costs speed, down to a floor, and pearls count only at the surface. Bubble streams refill the tank a little, once per dive, and jellyfish take air away. The water darkens in bands, so depth can be read at a glance.

## What the tests show

- Diving deep and turning back in time banked 609 points of pearls on average, staying shallow 439, and never turning back 101.

## In a full version

Shipwrecks and seasons, better tanks and bags, and a journal of real sea life.

## Similar open-source projects

- [KilledByAPixel/LittleJS](https://github.com/KilledByAPixel/LittleJS)

No code or art was copied from them.
