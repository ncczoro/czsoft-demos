# Idle Bakery · Tiệm Bánh Tự Chạy

<img src="../../../posters/en/idle-bakery.webp" width="270" alt="Idle Bakery on a phone screen">

Tap to bake, then buy helpers that bake for you. The shop goes on for up to eight hours while you are away.

Chạm để nướng bánh, rồi mua người và máy nướng thay bạn. Tiệm vẫn chạy tối đa tám giờ khi bạn đi vắng.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=idle-bakery` (add `&lang=vi` for Vietnamese).

## How to play

- Tap the loaf to bake. Buy helpers and they bake for you.
- The bakery goes on for up to eight hours while you are away.
- Earn stars by opening a new bakery: each adds 10%.

## How it is built

Each helper costs 15 per cent more than the one before, the usual curve of the genre: buying stays exciting and is never finished. Bread made while you were away is worked out from the clock when you return. A clock that was set back takes nothing away, and a damaged save starts a clean one.

## What the tests show

- Tapping three times a second buys the first oven after 5 seconds and earns two stars in 22 minutes.
- Buying ten at once costs exactly as much as buying one ten times.

## In a full version

Recipes, regular guests, seasonal goods, and saves that follow you to a new phone.

## Similar open-source projects

- [pmotschmann/Evolve](https://github.com/pmotschmann/Evolve)

No code or art was copied from them.
