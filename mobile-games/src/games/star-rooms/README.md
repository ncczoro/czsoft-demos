# Star Rooms · Mỗi Phòng Một Sao

<img src="../../../posters/en/star-rooms.webp" width="270" alt="Star Rooms on a phone screen">

Every row, every column and every room holds exactly one star, and stars never touch. Forty levels, each with exactly one answer.

Mỗi hàng, mỗi cột và mỗi phòng có đúng một ngôi sao, và các sao không chạm nhau. Bốn mươi màn, màn nào cũng chỉ có một đáp án.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=star-rooms` (add `&lang=vi` for Vietnamese).

## How to play

- One star in each row, each column and each room.
- Stars never touch, not even at a corner. Tap once for a dot, twice for a star.

## How it is built

The stars are placed first and a room grows around each. A search then looks for any other answer, and moves a wall to break it, until only the real one is left. Rooms have thick walls as well as colours, so the game works without seeing colour.

## What the tests show

- Forty levels from 5 × 5 to 9 × 9 each had exactly one answer.

## In a full version

One puzzle a day with a shared time ranking, larger boards with two stars, and hints that explain the reasoning.

## Similar open-source projects

- [brohitbrose/linkedin-games](https://github.com/brohitbrose/linkedin-games)

No code or art was copied from them.
