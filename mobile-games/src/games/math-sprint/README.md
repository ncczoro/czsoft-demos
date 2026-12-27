# Math Sprint · Tính Nhanh Như Thỏ

<img src="../../../posters/en/math-sprint.webp" width="270" alt="Math Sprint on a phone screen">

Pick the right answer and the rabbit runs on. The sums grow as you get better, and the wrong answers are the slips people really make.

Chọn đáp số đúng để chú thỏ chạy tiếp. Phép tính khó dần khi bạn giỏi lên, và các đáp án sai là những lỗi mọi người hay mắc thật.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=math-sprint` (add `&lang=vi` for Vietnamese).

## How to play

- Pick the answer. Every right one moves the rabbit forward.
- Answers in a row score more. A wrong one costs three seconds.
- The sums grow as you get better.

## How it is built

Wrong answers are not random numbers. They are typical slips: a forgotten carry, a neighbour in the times table, plus instead of minus. That makes the game useful for practice, because a slip shows what to work on. The level goes up after every three right answers.

## What the tests show

- 20,000 questions were worked out again from their text: every answer was right, a whole number, and offered exactly once.

## In a full version

A teacher's view of typical mistakes, sums by school year, and races between two pupils.

## Similar open-source projects

- [gcompris/GCompris-qt](https://github.com/gcompris/GCompris-qt)
- [tux4kids/tuxmath](https://github.com/tux4kids/tuxmath)

No code or art was copied from them.
