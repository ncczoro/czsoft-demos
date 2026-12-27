# Sudoku · Sudoku số học

<img src="../../../posters/en/sudoku.webp" width="270" alt="Sudoku on a phone screen">

A new sudoku every time you start, at three levels of difficulty. Each one is made on your phone and checked to have exactly one solution.

Mỗi lần bắt đầu là một đề sudoku mới, với ba mức độ khó. Đề được tạo ngay trên điện thoại và được kiểm tra chỉ có đúng một lời giải.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=sudoku` (add `&lang=vi` for Vietnamese).

## How to play

- Tap a square, then a number.
- Each row, column and box holds 1 to 9 once.

## How it is built

A search fills an empty grid at random, then takes numbers away in pairs for as long as one solution is left. It always tries the square with the fewest choices next, which keeps it fast enough to make a puzzle while you wait. The hint picks that same square: the one a person could reason about.

## What the tests show

- Thirty-six puzzles, with about 42, 34 and 27 numbers given, each had exactly one solution.

## In a full version

A daily puzzle for everyone, difficulty rated by the techniques it needs, streaks, and a printable page.

## Similar open-source projects

- [t-dillon/tdoku](https://github.com/t-dillon/tdoku)
- [robatron/sudoku.js](https://github.com/robatron/sudoku.js)

No code or art was copied from them.
