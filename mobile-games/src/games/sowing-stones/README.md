# Sowing Stones · Gieo Hạt Oware

<img src="../../../posters/en/sowing-stones.webp" width="270" alt="Sowing Stones on a phone screen">

Sow your seeds round the board one by one and capture twos and threes. Oware by tournament rules, alone or with two people on one phone.

Rải từng hạt vòng quanh bàn và ăn các ô có hai hoặc ba hạt. Oware theo luật thi đấu, chơi một mình hoặc hai người trên một máy.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=sowing-stones` (add `&lang=vi` for Vietnamese).

## How to play

- Tap one of your houses, in the bottom row. Its seeds are sown one by one round the board.
- End on a house over there with two or three seeds and you take them. Most seeds win.

## How it is built

The rules are those of tournaments, including the parts that most versions leave out: a side with no seeds must be fed, and a move may not take everything. The computer looks several moves ahead. On screen the seeds land one by one, so a beginner sees what a move does.

## What the tests show

- The hard computer took 100% of the points in 20 games against the easy one, and no move took it longer than 50 ms on a laptop.
- No seed is ever lost, and every game ends.

## In a full version

Play over the internet, lessons with small positions, and other games of the family such as kalah and Vietnam's ô ăn quan.

## Similar open-source projects

- [OMerkel/Oware](https://github.com/OMerkel/Oware)

No code or art was copied from them.
