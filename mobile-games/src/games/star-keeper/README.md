# Star Keeper · Người Giữ Sao

<img src="../../../posters/en/star-keeper.webp" width="270" alt="Star Keeper on a phone screen">

Walk with one thumb while your star shoots by itself. Pick up light, choose upgrades and hold out for three minutes until dawn.

Đi bằng một ngón cái, còn ngôi sao tự bắn. Nhặt ánh sáng, chọn nâng cấp và trụ ba phút đến khi trời sáng.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=star-keeper` (add `&lang=vi` for Vietnamese).

## How to play

- Drag anywhere to walk. Your star shoots by itself.
- Pick up light, choose an upgrade, and hold out for three minutes until dawn.

## How it is built

A stick appears wherever your thumb lands, so there is nothing to aim for. The number of shadows is capped and old gems melt into newer ones, which keeps the crowd big and the work per frame small. Time stands still while you choose an upgrade.

## What the tests show

- A simple test player who walks reached dawn in 9 of 12 nights; one who stands still falls after 26 seconds.

## In a full version

More keepers, places and bosses, a tree of permanent upgrades, and two players over the internet.

## Similar open-source projects

- [matthiasbroske/VampireSurvivorsClone](https://github.com/matthiasbroske/VampireSurvivorsClone)

No code or art was copied from them.
