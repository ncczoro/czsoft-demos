# Beat Lanes · Phím Nhạc Rơi

<img src="../../../posters/en/beat-lanes.webp" width="270" alt="Beat Lanes on a phone screen">

Tap a lane when its note reaches the line: your taps play the tune, and a missed note stays silent. Five old songs, then the same ones faster.

Chạm vào cột khi nốt rơi tới vạch: chính bạn chơi giai điệu, nốt bỏ lỡ thì im lặng. Năm bài hát xưa, rồi chơi lại nhanh hơn.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=beat-lanes` (add `&lang=vi` for Vietnamese).

## How to play

- Tap a lane when its note reaches the line. Your taps play the tune.
- On a keyboard: the arrows, or D F J K.
- Five old songs, then the same ones faster.

## How it is built

There are no sound files. Every note is made in the browser at the moment you hit it, so the tune is truly in your hands and nothing has to be downloaded. The songs are written as plain text, and all are old enough to belong to everyone, such as Beethoven's Ode to Joy from 1824.

## What the tests show

- Songs have 42 to 70 notes, last 26 to 34 seconds and never ask for more than 4 notes in a second.
- Playing on the beat gets everything; tapping at random gets little.

## In a full version

Your own songs, more lanes, a check for the delay of wireless headphones, and duets on two phones.

## Similar open-source projects

- [bemusic/bemuse](https://github.com/bemusic/bemuse)

No code or art was copied from them.
