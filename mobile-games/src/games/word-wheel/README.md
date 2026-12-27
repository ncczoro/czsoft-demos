# Word Wheel · Vòng Chữ

<img src="../../../posters/en/word-wheel.webp" width="270" alt="Word Wheel on a phone screen">

Slide across the wheel to build words and fill the board. English uses letters. Vietnamese uses syllables, because that is how its words are built.

Trượt qua vòng tròn để ghép từ và điền kín bảng. Tiếng Anh dùng chữ cái. Tiếng Việt dùng tiếng, vì từ tiếng Việt được tạo nên như thế.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=word-wheel` (add `&lang=vi` for Vietnamese).

## How to play

- Slide over the letters to spell a word, or tap them one by one.
- Find every word on the board.

## How it is built

Translating a word game does not work, so the two versions share code but not content. English wheels hold six letters. Vietnamese is written in syllables, so its wheels hold syllables that join into compounds: giáo + viên, sinh + viên. Extra English words come from Webster's Second of 1934, which is in the public domain.

## What the tests show

- English has 16 wheels with 128 words to find and 1,216 bonus words; Vietnamese has 16 wheels with 96 words and 68 bonus words.

## In a full version

Hundreds of wheels, more languages with their own building blocks, and a daily wheel to share.

## Similar open-source projects

- [words/an-array-of-english-words](https://github.com/words/an-array-of-english-words)

No code or art was copied from them.
