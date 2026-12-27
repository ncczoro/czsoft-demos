# Pocket Squad · Biệt Đội Bỏ Túi

<img src="../../../posters/en/pocket-squad.webp" width="270" alt="Pocket Squad on a phone screen">

Buy animals, join twins and put them in order. The fights run by themselves, and with no chance in them, the order you chose decides.

Mua thú, gộp hai con giống nhau và xếp thứ tự. Trận đấu tự chạy, không có may rủi, nên thứ tự bạn chọn quyết định tất cả.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=pocket-squad` (add `&lang=vi` for Vietnamese).

## How to play

- Tap an animal in the shop, then a place in your line. Two of a kind join and grow.
- The fights run by themselves. The one on the right goes first.
- Get through ten rounds with four lives.

## How it is built

A fight is worked out in one go and then shown step by step. Everyone who has fainted leaves at the same moment on both sides, otherwise the team that is looked at first would have an edge. Rivals are built by the same rules, with a few coins less than you have.

## What the tests show

- A sensible shopper got through all ten rounds in 129 of 200 runs; one who never shops does not.
- Equal lines draw, and swapping the sides swaps the result.

## In a full version

Matches against other players' saved lines, more animals each season, and a book of everything you have met.

## Similar open-source projects

- [Mnilax/poketide](https://github.com/Mnilax/poketide)

No code or art was copied from them.
