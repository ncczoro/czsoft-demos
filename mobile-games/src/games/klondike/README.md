# Klondike Solitaire · Xếp Bài Klondike

<img src="../../../posters/en/klondike.webp" width="270" alt="Klondike Solitaire on a phone screen">

The classic patience, with large cards and one-tap moves. A solver has won every deal before you see it, so there is always a way to finish.

Trò xếp bài kinh điển, lá bài lớn, chạm một lần là đi. Ván nào cũng được máy giải thắng trước khi chia, nên luôn có cách để hoàn thành.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=klondike` (add `&lang=vi` for Vietnamese).

## How to play

- Tap a card and it goes where it fits, or drag it. Tap the stock for a new card.
- Columns go down in turning colours. Bring all four suits home, ace to king.
- Every deal can be won.

## How it is built

Dealing at random leaves some games that nobody can win. Here a solver plays each new deal first and deals again if it cannot finish, which takes a fraction of a second. The hint button asks the same solver from where you are now. A tap sends a card to the most useful place, and undo goes back hundreds of moves.

## What the tests show

- All 60 deals in the tests were won: each solution was played out under the real rules.
- No deal took longer than 0.2 seconds on a laptop, solving included.

## In a full version

Drawing three cards, a daily deal, statistics, and more games of the family such as FreeCell and Spider.

## Similar open-source projects

- [nielssp/csol](https://github.com/nielssp/csol)
- [brianstrauch/solitaire-tui](https://github.com/brianstrauch/solitaire-tui)

No code or art was copied from them.
