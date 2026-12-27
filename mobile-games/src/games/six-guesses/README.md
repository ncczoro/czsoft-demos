# Six Guesses · Sáu Lượt Đoán

<img src="../../../posters/en/six-guesses.webp" width="270" alt="Six Guesses on a phone screen">

Find the five-letter word in six tries: one shared word a day, or as many as you like. Marks show with lines and corners as well as colour.

Tìm từ năm chữ cái trong sáu lượt: mỗi ngày một từ chung, hoặc chơi tùy thích. Kết quả hiện bằng gạch và góc chứ không chỉ bằng màu.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=six-guesses` (add `&lang=vi` for Vietnamese).

## How to play

- Find the five-letter word in six tries.
- Green with a line: right place. Amber with a corner: in the word, but elsewhere.

## How it is built

The word of the day is worked out from the date, so everyone has the same one without a server, and no word returns before the whole list has been used. In Vietnamese, accents and spaces are left out: cà phê becomes CAPHE. Today's guesses stay on the phone, so closing the game gives no second chance.

## What the tests show

- 215 English and 107 Vietnamese answers: all have five letters once accents and spaces are gone, and none repeats.
- A letter is never marked more often than the word contains it.

## In a full version

A result to share without giving the word away, streaks, more languages, and word lists for a subject.

## Similar open-source projects

- [lynn/hello](https://github.com/lynn/hello)

No code or art was copied from them.
