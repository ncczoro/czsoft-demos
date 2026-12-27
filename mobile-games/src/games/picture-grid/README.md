# Picture Grid · Tô Ô Thành Tranh

<img src="../../../posters/en/picture-grid.webp" width="270" alt="Picture Grid on a phone screen">

Numbers beside each row and column say which squares to fill. Get them right and a picture appears. No picture ever needs a guess.

Các con số ở đầu hàng và cột cho biết ô nào cần tô. Tô đúng hết thì bức tranh hiện ra. Không bức nào phải đoán mò.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=picture-grid` (add `&lang=vi` for Vietnamese).

## How to play

- Numbers say how many squares in a row are filled, in order.
- Fill them all and a picture appears.

## How it is built

For one line, the game lays the clue in every way that still fits and keeps what all of them share. Doing that line after line is how a person solves it, so a picture that this method finishes never needs a guess. The hint uses the same step to show one square that follows from what you have.

## What the tests show

- All 24 pictures were solved line by line, without a guess.

## In a full version

Larger and coloured pictures, sets by theme, and a tool that turns a drawing into a puzzle and says whether it is fair.

## Similar open-source projects

- [HandsomeOne/Nonogram](https://github.com/HandsomeOne/Nonogram)

No code or art was copied from them.
