# Cloud Climber · Nhảy Lên Mây

<img src="../../../posters/en/cloud-climber.webp" width="270" alt="Cloud Climber on a phone screen">

The frog jumps by itself; you steer it from cloud to cloud. Leave on one side and come in on the other. How high can you go?

Chú ếch tự nhảy, bạn lái nó từ đám mây này sang đám mây khác. Ra mép này sẽ vào mép kia. Bạn lên cao được đến đâu?

Play it with `npm run dev` in `mobile-games`, then open
`http://localhost:5173/play.html?g=cloud-climber` (add `&lang=vi` for Vietnamese).

## How to play

- The frog jumps by itself. Drag left and right to steer.
- Out on one side, in on the other. Grey clouds hold only once.

## How it is built

The game always lays one main way up. Before placing its next cloud it works out how far the frog can travel sideways during a jump, and keeps the cloud within reach. Thin clouds hold only once, and they are never the only way. Day turns to evening and night as you climb.

## What the tests show

- The numbers show that every step can be made, and a test climber went 2,000 metres up on each of 12 ways without a fall.

## In a full version

Springs, wings and other helpers, characters to unlock, marks where friends fell, and a course of the week.

## Similar open-source projects

- [kubowania/Doodle-Jump](https://github.com/kubowania/Doodle-Jump)

No code or art was copied from them.
