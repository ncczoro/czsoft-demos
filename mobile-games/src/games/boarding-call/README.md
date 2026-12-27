# Boarding Call · Mời Khách Lên Xe

<img src="../../../posters/en/boarding-call.webp" width="270" alt="Boarding Call on a phone screen">

Call people out of a crowded hall and onto buses that take one colour each. Others wait on a bench with five places, so the order matters.

Mời khách rời sảnh đông để lên xe, mỗi xe chỉ chở một màu. Người khác màu ngồi chờ ở băng ghế năm chỗ, nên thứ tự rất quan trọng.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=boarding-call` (add `&lang=vi` for Vietnamese).

## How to play

- Tap people to call them. Each bus takes one colour.
- The others wait on the bench: five places, no more.

## How it is built

The hall is emptied first, in a random order that works, and people get their colours along the way so that the bench never overflows. Playing that order back is a solution, so every level has one. Each colour also has its own sign on people and buses.

## What the tests show

- Forty levels with 12 to 48 people: in each one the solution was played back until the hall was empty.

## In a full version

Lifts and doors, passengers with luggage, and levels made from a real station's plan.

## Similar open-source projects

- [fparro-netizen/bus-jam](https://github.com/fparro-netizen/bus-jam)

No code or art was copied from them.
