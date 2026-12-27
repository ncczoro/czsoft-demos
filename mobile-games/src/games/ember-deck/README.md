# Ember Deck · Bộ Bài Lửa Nhỏ

<img src="../../../posters/en/ember-deck.webp" width="270" alt="Ember Deck on a phone screen">

Nine fights with a small deck that you build along the way. The enemy always shows its next move, so each turn is a plan, not a gamble.

Chín trận đấu với bộ bài nhỏ bạn xây dần trên đường. Đối thủ luôn cho thấy việc sắp làm, nên mỗi lượt là một kế hoạch, không phải may rủi.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=ember-deck` (add `&lang=vi` for Vietnamese).

## How to play

- Tap a card to read it, tap it again to play it. You have 3 energy a turn.
- The enemy always shows what it will do next. Block it, or strike first.
- Choose a new card after each fight. The ninth is the Frost King.

## How it is built

Sixteen cards and six enemies are enough for burn, block, weakness and power to work together. A test player plays hundreds of runs in seconds. It shows that the game is hard but fair, and that choosing cards matters: without new ones almost no run is won.

## What the tests show

- A simple player won 49 of 200 runs; the same player without new cards won 4.
- No card is ever lost: hand and piles always add up to the deck.

## In a full version

More cards, relics and paths to choose from, three characters, and saved runs.

## Similar open-source projects

- [oskarrough/slaytheweb](https://github.com/oskarrough/slaytheweb)
- [guladam/deck_builder_tutorial](https://github.com/guladam/deck_builder_tutorial)

No code or art was copied from them.
