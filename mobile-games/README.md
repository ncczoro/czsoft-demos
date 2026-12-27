# Mobile games: 50 small games you can play · 50 trò chơi di động chơi được

Fifty games for phones, written in TypeScript and drawn on a canvas: puzzles, logic, words, arcade, action, strategy,
board games of the world, cards and dice, sport and rhythm. Each works with one finger or a keyboard, in English and
Vietnamese, without an app store, an account, ads or anything to buy. Each folder has its own README.

Năm mươi trò chơi cho điện thoại, viết bằng TypeScript và vẽ trên canvas: giải đố, suy luận, chữ, phản xạ, hành động,
chiến thuật, cờ bàn thế giới, bài và xúc xắc, thể thao và nhịp điệu. Trò nào cũng chơi được bằng một ngón tay hoặc bàn
phím, bằng tiếng Việt và tiếng Anh, không cần cửa hàng ứng dụng, tài khoản, quảng cáo hay mua gì cả.

Shown on the CZsoft site at [czsoft.fyi/en/mobile-games](https://czsoft.fyi/en/mobile-games)
(Vietnamese: [czsoft.fyi/game-di-dong](https://czsoft.fyi/game-di-dong)).

## Run it

Node 24 or later.

```sh
npm install
npm run dev        # the gallery on http://localhost:5173; add ?lang=vi for Vietnamese
npm test           # 340 tests: rules, solvers, the engine, and random play of every game
npm run check      # type check
npm run build      # the gallery as a static site in dist/
npm run smoke      # after a build: plays every game in Chrome at phone size, in both languages
npm run measure    # after a build: download size, time per frame, and the facts the tests found
npm run posters    # after a build: the pictures in posters/
npm run export     # the files the CZsoft site copies, with a checksum for each
```

`smoke`, `measure` and `posters` drive an installed Chrome (or Chromium: set `CHROME`) directly, so there is nothing
else to install.

## What every game keeps to

1. **Fair by proof, not by feeling.** Levels are solved before they are shown: deals can be won, boards need no
   guess, gates can be reached. Tests play thousands of games to check it, and print the numbers quoted in the READMEs.
2. **Light.** Engine, game and styles together stay under 20 KB, gzipped. There are no images, fonts or sound files to
   load: everything is drawn and played in code.
3. **One hand is enough,** and so is a keyboard. Whatever can be dragged can also be tapped, and nothing depends on
   colour alone.
4. **Calm.** It pauses when you look away, respects the "reduce motion" setting, has no fast flashing, and sound is one tap
   from off.
5. **Private.** Best scores, levels, today's word, the saved bakery and the sound setting stay in the browser. Nothing
   is sent anywhere.
6. **No gambling.** No stakes, prizes or purchases, also where there are cards and dice.
7. **For the whole world.** No borders on maps (there are no maps), only capitals nobody disputes, and own names for
   games whose usual name is a trademark.

## How it is built

- `src/engine/` is a small engine: a stage of 360 × 640 units that fits any screen, 60 fixed updates a second whatever
  the display does, taps, drags, swipes and keys, a score bar and panels in HTML, sound made with Web Audio, and
  effects. It draws only when something changes, to save battery.
- `src/games/<id>/rules.ts` holds the rules without a screen, so tests and computer players run thousands of games a
  second. `game.ts` draws them and handles input. `rules.test.ts` proves what the README says.
- `src/shared/` has what several games use: a search for board games, cards, quizzes, pictures.
- `test/games.test.ts` plays all games with random taps, drags and keys on a strict stand-in for the canvas that
  refuses what a browser would refuse.

There are no runtime dependencies. Bigger games need an engine; the ones we would look at first are
[Phaser](https://github.com/phaserjs/phaser), [PixiJS](https://github.com/pixijs/pixijs),
[Three.js](https://github.com/mrdoob/three.js) and [Godot](https://github.com/godotengine/godot).

### Add a game

Make `src/games/<id>/` with `rules.ts`, `rules.test.ts` (with a `fact(...)` line) and `game.ts` that exports
`define({ … })`; add the id to `src/games/index.ts`. The shared tests, `smoke`, `measure` and `posters` pick it up.

## Measured

Apple M2, Node 24, Chrome, 28 December 2026 (`npm run measure`; every number is in
[`measurements.json`](measurements.json)).

- **Download**: 11 to 17.5 KB per game with the engine and styles, gzipped.
- **Work per frame**: under 3 ms on the main thread (95th percentile) with the processor slowed four times. A frame at
  60 per second has 16.7 ms. The graphics chip's part is not included.
- **Smoke test**: 100 of 100 runs pass: fifty games in two languages, at 320 × 480, 740 × 340 and 1280 × 800, with the
  system's letters and with wide ones.

## Not included

- **Not tried on real phones.** Chrome's phone mode checks layout, touch and speed, not the feel in the hand, iOS
  Safari, or how sound behaves on every device.
- Screen readers hear what happens in the games that go by turns; fast games still need eyes.
- No app-store packages, accounts, online play, leaderboards or purchases. Each README says what a full version would
  add.

## Sources

- Bonus words of Word Wheel: Webster's Second International, 1934, in the public domain, as shipped with BSD systems.
- Tunes of Beat Lanes: old melodies in the public domain, written out by hand.
- Rules of old board games: the Abapa rules for oware; brandubh as reconstructed by today's players; the Royal Game of
  Ur by the simple rules read from a Babylonian tablet of 177 BC.
- The projects listed under "Similar open-source projects" were found while researching. No code or art was copied.

## The games

### Match, merge and sort · Ghép, gộp và phân loại

<table>
<tr>
<td valign="top" width="20%"><a href="src/games/block-garden"><img src="posters/en/block-garden.webp" width="150" alt=""><br><b>Block Garden</b></a></td>
<td valign="top" width="20%"><a href="src/games/colour-pour"><img src="posters/en/colour-pour.webp" width="150" alt=""><br><b>Colour Pour</b></a></td>
<td valign="top" width="20%"><a href="src/games/gem-cascade"><img src="posters/en/gem-cascade.webp" width="150" alt=""><br><b>Gem Cascade</b></a></td>
<td valign="top" width="20%"><a href="src/games/merge-cafe"><img src="posters/en/merge-cafe.webp" width="150" alt=""><br><b>Merge Café</b></a></td>
<td valign="top" width="20%"><a href="src/games/orchard-drop"><img src="posters/en/orchard-drop.webp" width="150" alt=""><br><b>Orchard Drop</b></a></td>
</tr>
</table>

### Ways out and order · Gỡ rối và tìm đường

<table>
<tr>
<td valign="top" width="20%"><a href="src/games/arrow-away"><img src="posters/en/arrow-away.webp" width="150" alt=""><br><b>Arrow Away</b></a></td>
<td valign="top" width="20%"><a href="src/games/boarding-call"><img src="posters/en/boarding-call.webp" width="150" alt=""><br><b>Boarding Call</b></a></td>
<td valign="top" width="20%"><a href="src/games/garden-pipes"><img src="posters/en/garden-pipes.webp" width="150" alt=""><br><b>Garden Pipes</b></a></td>
<td valign="top" width="20%"><a href="src/games/let-me-out"><img src="posters/en/let-me-out.webp" width="150" alt=""><br><b>Let Me Out</b></a></td>
<td valign="top" width="20%"><a href="src/games/tile-trio"><img src="posters/en/tile-trio.webp" width="150" alt=""><br><b>Tile Trio</b></a></td>
</tr>
</table>

### Logic · Suy luận

<table>
<tr>
<td valign="top" width="20%"><a href="src/games/sudoku"><img src="posters/en/sudoku.webp" width="150" alt=""><br><b>Sudoku</b></a></td>
<td valign="top" width="20%"><a href="src/games/picture-grid"><img src="posters/en/picture-grid.webp" width="150" alt=""><br><b>Picture Grid</b></a></td>
<td valign="top" width="20%"><a href="src/games/quiet-cats"><img src="posters/en/quiet-cats.webp" width="150" alt=""><br><b>Quiet Cats</b></a></td>
<td valign="top" width="20%"><a href="src/games/star-rooms"><img src="posters/en/star-rooms.webp" width="150" alt=""><br><b>Star Rooms</b></a></td>
<td valign="top" width="20%"><a href="src/games/night-lights"><img src="posters/en/night-lights.webp" width="150" alt=""><br><b>Night Lights</b></a></td>
</tr>
</table>

### Words and quizzes · Chữ và đố vui

<table>
<tr>
<td valign="top" width="20%"><a href="src/games/letter-hunt"><img src="posters/en/letter-hunt.webp" width="150" alt=""><br><b>Letter Hunt</b></a></td>
<td valign="top" width="20%"><a href="src/games/word-wheel"><img src="posters/en/word-wheel.webp" width="150" alt=""><br><b>Word Wheel</b></a></td>
<td valign="top" width="20%"><a href="src/games/six-guesses"><img src="posters/en/six-guesses.webp" width="150" alt=""><br><b>Six Guesses</b></a></td>
<td valign="top" width="20%"><a href="src/games/capital-dash"><img src="posters/en/capital-dash.webp" width="150" alt=""><br><b>Capital Dash</b></a></td>
<td valign="top" width="20%"><a href="src/games/flag-quiz"><img src="posters/en/flag-quiz.webp" width="150" alt=""><br><b>Flag Quiz</b></a></td>
</tr>
</table>

### One-finger arcade · Phản xạ một ngón

<table>
<tr>
<td valign="top" width="20%"><a href="src/games/sky-hopper"><img src="posters/en/sky-hopper.webp" width="150" alt=""><br><b>Sky Hopper</b></a></td>
<td valign="top" width="20%"><a href="src/games/stack-tower"><img src="posters/en/stack-tower.webp" width="150" alt=""><br><b>Stack Tower</b></a></td>
<td valign="top" width="20%"><a href="src/games/garden-snake"><img src="posters/en/garden-snake.webp" width="150" alt=""><br><b>Garden Snake</b></a></td>
<td valign="top" width="20%"><a href="src/games/brick-light"><img src="posters/en/brick-light.webp" width="150" alt=""><br><b>Brick Light</b></a></td>
<td valign="top" width="20%"><a href="src/games/lane-rush"><img src="posters/en/lane-rush.webp" width="150" alt=""><br><b>Lane Rush</b></a></td>
</tr>
</table>

### Action and adventure · Hành động và phiêu lưu

<table>
<tr>
<td valign="top" width="20%"><a href="src/games/star-keeper"><img src="posters/en/star-keeper.webp" width="150" alt=""><br><b>Star Keeper</b></a></td>
<td valign="top" width="20%"><a href="src/games/comet-patrol"><img src="posters/en/comet-patrol.webp" width="150" alt=""><br><b>Comet Patrol</b></a></td>
<td valign="top" width="20%"><a href="src/games/dungeon-steps"><img src="posters/en/dungeon-steps.webp" width="150" alt=""><br><b>Dungeon Steps</b></a></td>
<td valign="top" width="20%"><a href="src/games/pearl-diver"><img src="posters/en/pearl-diver.webp" width="150" alt=""><br><b>Pearl Diver</b></a></td>
<td valign="top" width="20%"><a href="src/games/cloud-climber"><img src="posters/en/cloud-climber.webp" width="150" alt=""><br><b>Cloud Climber</b></a></td>
</tr>
</table>

### Strategy and building · Chiến thuật và xây dựng

<table>
<tr>
<td valign="top" width="20%"><a href="src/games/lantern-line"><img src="posters/en/lantern-line.webp" width="150" alt=""><br><b>Lantern Line</b></a></td>
<td valign="top" width="20%"><a href="src/games/signal-box"><img src="posters/en/signal-box.webp" width="150" alt=""><br><b>Signal Box</b></a></td>
<td valign="top" width="20%"><a href="src/games/island-town"><img src="posters/en/island-town.webp" width="150" alt=""><br><b>Island Town</b></a></td>
<td valign="top" width="20%"><a href="src/games/idle-bakery"><img src="posters/en/idle-bakery.webp" width="150" alt=""><br><b>Idle Bakery</b></a></td>
<td valign="top" width="20%"><a href="src/games/pocket-squad"><img src="posters/en/pocket-squad.webp" width="150" alt=""><br><b>Pocket Squad</b></a></td>
</tr>
</table>

### Board games of the world · Cờ bàn thế giới

<table>
<tr>
<td valign="top" width="20%"><a href="src/games/sowing-stones"><img src="posters/en/sowing-stones.webp" width="150" alt=""><br><b>Sowing Stones</b></a></td>
<td valign="top" width="20%"><a href="src/games/nine-mills"><img src="posters/en/nine-mills.webp" width="150" alt=""><br><b>Nine Mills</b></a></td>
<td valign="top" width="20%"><a href="src/games/five-in-a-row"><img src="posters/en/five-in-a-row.webp" width="150" alt=""><br><b>Five in a Row</b></a></td>
<td valign="top" width="20%"><a href="src/games/kings-table"><img src="posters/en/kings-table.webp" width="150" alt=""><br><b>King's Table</b></a></td>
<td valign="top" width="20%"><a href="src/games/royal-ur"><img src="posters/en/royal-ur.webp" width="150" alt=""><br><b>Royal Game of Ur</b></a></td>
</tr>
</table>

### Cards, tiles and dice · Bài, quân cờ và xúc xắc

<table>
<tr>
<td valign="top" width="20%"><a href="src/games/klondike"><img src="posters/en/klondike.webp" width="150" alt=""><br><b>Klondike Solitaire</b></a></td>
<td valign="top" width="20%"><a href="src/games/mahjong-pairs"><img src="posters/en/mahjong-pairs.webp" width="150" alt=""><br><b>Mahjong Pairs</b></a></td>
<td valign="top" width="20%"><a href="src/games/pattern-pairs"><img src="posters/en/pattern-pairs.webp" width="150" alt=""><br><b>Pattern Pairs</b></a></td>
<td valign="top" width="20%"><a href="src/games/ember-deck"><img src="posters/en/ember-deck.webp" width="150" alt=""><br><b>Ember Deck</b></a></td>
<td valign="top" width="20%"><a href="src/games/yacht-dice"><img src="posters/en/yacht-dice.webp" width="150" alt=""><br><b>Yacht Dice</b></a></td>
</tr>
</table>

### Sport, rhythm and numbers · Thể thao, nhịp điệu và con số

<table>
<tr>
<td valign="top" width="20%"><a href="src/games/mini-golf"><img src="posters/en/mini-golf.webp" width="150" alt=""><br><b>Mini Golf</b></a></td>
<td valign="top" width="20%"><a href="src/games/penalty-kick"><img src="posters/en/penalty-kick.webp" width="150" alt=""><br><b>Penalty Kick</b></a></td>
<td valign="top" width="20%"><a href="src/games/beat-lanes"><img src="posters/en/beat-lanes.webp" width="150" alt=""><br><b>Beat Lanes</b></a></td>
<td valign="top" width="20%"><a href="src/games/air-hockey"><img src="posters/en/air-hockey.webp" width="150" alt=""><br><b>Air Hockey</b></a></td>
<td valign="top" width="20%"><a href="src/games/math-sprint"><img src="posters/en/math-sprint.webp" width="150" alt=""><br><b>Math Sprint</b></a></td>
</tr>
</table>
