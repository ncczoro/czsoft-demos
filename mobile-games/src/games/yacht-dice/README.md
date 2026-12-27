# Yacht Dice · Xúc Xắc Du Thuyền

<img src="../../../posters/en/yacht-dice.webp" width="270" alt="Yacht Dice on a phone screen">

Throw five dice up to three times, keep the good ones and fill thirteen boxes. Alone, for two, or against a computer that knows the odds.

Gieo năm viên xúc xắc tối đa ba lần, giữ viên tốt và điền mười ba ô. Chơi một mình, hai người, hoặc đấu với máy biết tính xác suất.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=yacht-dice` (add `&lang=vi` for Vietnamese).

## How to play

- Throw up to three times. Tap the dice you want to keep in between.
- Then tap a box, and tap it again to write the score. Each box is used once.
- 63 points on the left side bring 35 more.

## How it is built

For any five dice the computer works out exactly which to keep, over every throw that can still come. There is no guessing and no training: the odds of five dice are small enough to count in full on a phone. No stakes and no prizes: it is a family game.

## What the tests show

- Playing by these sums scores 234 points on average; keeping random dice in six turns out of ten scores 148. A decision takes less than 5 ms on a laptop.

## In a full version

Play over the internet, a review of your choices against the best ones, and house rules.

## Similar open-source projects

- [dionhaefner/yahtzotron](https://github.com/dionhaefner/yahtzotron)

No code or art was copied from them.
