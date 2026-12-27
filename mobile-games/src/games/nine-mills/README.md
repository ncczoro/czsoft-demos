# Nine Mills · Cờ Cối Xay

<img src="../../../posters/en/nine-mills.webp" width="270" alt="Nine Mills on a phone screen">

Place nine pieces, then slide them along the lines. Three in a row close a mill and take a piece from the other side.

Đặt chín quân rồi trượt theo các đường kẻ. Ba quân thẳng hàng khép thành một cối và ăn một quân của bên kia.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=nine-mills` (add `&lang=vi` for Vietnamese).

## How to play

- First place your nine pieces, then move them along the lines.
- Three in a row is a mill: take one piece from the other side.
- With three pieces left you may jump. With two you have lost.

## How it is built

A game has three parts with rules of their own: placing, moving, and jumping once you are down to three pieces. The computer looks first at the points that close a mill or stop one, which lets it search deeper in the same time. One side wears rings and the other crosses, so colour is not needed.

## What the tests show

- The hard computer took 100% of the points in 12 games against the easy one, and no move took it longer than 50 ms on a laptop.
- Games always end, and pieces never appear from nowhere.

## In a full version

Play over the internet, a review that shows the moment a game turned, and the versions with six and twelve pieces.

## Similar open-source projects

- [calcitem/Sanmill](https://github.com/calcitem/Sanmill)

No code or art was copied from them.
