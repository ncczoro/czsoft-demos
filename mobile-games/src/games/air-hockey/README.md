# Air Hockey · Khúc Côn Cầu Bàn

<img src="../../../posters/en/air-hockey.webp" width="270" alt="Air Hockey on a phone screen">

Push the puck into the far goal with your finger. Play against the computer, or put the phone on the table between two people.

Dùng ngón tay đẩy bóng dẹt vào khung thành bên kia. Đấu với máy, hoặc đặt điện thoại lên bàn giữa hai người.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=air-hockey` (add `&lang=vi` for Vietnamese).

## How to play

- Move your mallet with a finger and knock the puck into the far goal.
- Two people can share one phone, one at each end.
- First to five goals wins.

## How it is built

The mallet stands a little ahead of the finger, so your hand does not hide it. The computer covers its goal, gets behind the puck when it is slow, and shoots straight or off a side wall. Its guesses are a little off for fast pucks, as a person's are. After seven seconds in one half, the puck goes to the other side.

## What the tests show

- The hard computer beat the easy one in 20 of 20 matches; a match takes about 120 seconds.
- However wildly the mallets move, the puck stays on the table.

## In a full version

Play over the internet, tournaments, tables with obstacles, and a tablet mode for four.

## Similar open-source projects

- [piqnt/planck.js](https://github.com/piqnt/planck.js)

No code or art was copied from them.
