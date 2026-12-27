# Let Me Out · Mở Đường Lấy Xe

<img src="../../../posters/en/let-me-out.webp" width="270" alt="Let Me Out on a phone screen">

Slide the cars aside and drive the white one out. Sixty levels from easy to hard, each with its shortest way out proven by a full search.

Trượt các xe sang bên để đưa xe trắng ra ngoài. Sáu mươi màn từ dễ đến khó, màn nào cũng có số nước ít nhất được chứng minh.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=let-me-out` (add `&lang=vi` for Vietnamese).

## How to play

- Slide the cars to open a way.
- Drive the white car out on the right.

## How it is built

A script filled car parks at random and searched every position each one can reach. It kept one for each step of difficulty. The game stores each level as 36 letters. The hint button runs the same search from wherever you are, so it always knows the next move.

## What the tests show

- All 60 levels were solved again from scratch: the shortest way out takes 3 to 27 moves, exactly as the game says.

## In a full version

Hundreds of levels from the same script, larger car parks, and a daily puzzle with a shared ranking.

## Similar open-source projects

- [fogleman/rush](https://github.com/fogleman/rush)

No code or art was copied from them.
