# Comet Patrol · Tuần Tra Sao Chổi

<img src="../../../posters/en/comet-patrol.webp" width="270" alt="Comet Patrol on a phone screen">

Slide to steer; the ship shoots by itself. Break the comets, dodge the pieces and beat the big one that ends every fourth wave.

Trượt để lái, tàu tự bắn. Bắn vỡ sao chổi, né các mảnh vỡ và hạ con trùm kết thúc mỗi đợt thứ tư.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=comet-patrol` (add `&lang=vi` for Vietnamese).

## How to play

- Slide to steer. The ship shoots by itself.
- Break the comets, dodge what is left, and beat the big one in every fourth wave.

## How it is built

A hit splits a comet into two smaller ones, so careless shooting fills the sky. The big one fires in a fan that always has a gap, and then the gap moves: there is always a place to stand. New comets wait until there is room for them.

## What the tests show

- A pilot who dodges reached waves 17 to 19 in ten tries; one who stays put reached 2 to 4.

## In a full version

Ships with their own weapons, planets as places, online scores, and a two-player mode.

## Similar open-source projects

- [kevinroast/Asteroids-Reloaded](https://github.com/kevinroast/Asteroids-Reloaded)

No code or art was copied from them.
