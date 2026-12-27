# Royal Game of Ur · Cờ Hoàng Gia Ur

<img src="../../../posters/en/royal-ur.webp" width="270" alt="Royal Game of Ur on a phone screen">

Throw the dice and race seven pieces home. Land on a rival to send it back, and on a rosette to throw again.

Gieo xúc xắc và đua bảy quân về đích. Đi trúng quân bên kia thì quân đó phải về lại từ đầu, dừng ở ô hoa thì được gieo thêm.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=royal-ur` (add `&lang=vi` for Vietnamese).

## How to play

- Throw the dice, then tap a piece to move it. Bring all seven home.
- Land on the other side to send that piece back. A rosette gives another throw.
- The rosette in the middle is safe.

## How it is built

The game follows the simple rules read from a Babylonian tablet of 177 BC. Its four dice work like four coins, so two is the most common throw. The computer weighs every throw by its chance, for itself and for you, and picks the move with the best average.

## What the tests show

- Hard beat easy in 194 of 200 games, though luck has its say; a game takes 153 throws on average.
- The dice give 0 to 4 as often as four coins do.

## In a full version

The longer historic rules, a tour of the real finds, and play between a school class and a museum.

## Similar open-source projects

- [RoyalUr/RoyalUr.net](https://github.com/RoyalUr/RoyalUr.net)
- [RoyalUr/RoyalUr-Analysis](https://github.com/RoyalUr/RoyalUr-Analysis)

No code or art was copied from them.
