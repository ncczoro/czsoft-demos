# Pattern Pairs · Hoa Văn Song Đôi

<img src="../../../posters/en/pattern-pairs.webp" width="270" alt="Pattern Pairs on a phone screen">

Turn over two cards at a time and find the pairs. Twelve patterns from cloth and tiles around the world, and each pair tells you its name.

Mỗi lượt lật hai thẻ để tìm cặp giống nhau. Mười hai hoa văn từ vải và gạch khắp thế giới, tìm được cặp nào thì hiện tên cặp đó.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=pattern-pairs` (add `&lang=vi` for Vietnamese).

## How to play

- Turn over two cards at a time and find the pairs.
- Every pattern comes from cloth or tiles somewhere in the world.

## How it is built

Every pattern is drawn in code, from tartan to seigaiha waves, so the whole set is smaller than one photo and sharp at any size. Tapping while two wrong cards are open covers them at once, so nobody has to wait. Screen readers hear the pattern's name as the card turns.

## What the tests show

- With a perfect memory a board takes 1.53 to 1.57 turns a pair, which is what the score is measured against.

## In a full version

Your own card sets, two players on one phone, and a page for each pattern with its history.

## Similar open-source projects

- [btmills/geopattern](https://github.com/btmills/geopattern)

No code or art was copied from them.
