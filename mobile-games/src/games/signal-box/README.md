# Signal Box · Người Gác Ghi Tàu

<img src="../../../posters/en/signal-box.webp" width="270" alt="Signal Box on a phone screen">

Tap the switches so that every train reaches the station with its own colour and sign. The next trains are shown, so there is time to plan.

Chạm vào ghi để tàu nào cũng về đúng ga cùng màu và cùng ký hiệu. Những tàu sắp tới được hiện sẵn, nên có thời gian tính trước.

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=signal-box` (add `&lang=vi` for Vietnamese).

## How to play

- Tap a switch to turn it. Send every train to the station with its colour and sign.
- Three trains at the wrong station and the day is over.

## How it is built

The track splits in two again and again, a form in which lines never cross. That lets the game work out which way every switch must point for each train, and how many taps a second a level demands. Stations have a sign as well as a colour, on the roof and on the train.

## What the tests show

- All 1,140 trains of levels 1 to 40 were brought home with at most three taps a second; leaving the switches alone loses.

## In a full version

Trains of different length, stations that close, night shifts, and tracks taken from a real network.

## Similar open-source projects

- [OpenTTD/OpenTTD](https://github.com/OpenTTD/OpenTTD)

No code or art was copied from them.
