# Driver route app · Ứng dụng tuyến giao hàng

A phone app for a delivery driver. It puts the day's stops in a short driving order and shows them on a map.
At each stop the driver records proof of delivery: who received it, their signature, and the cash collected.
If a stop fails, the driver records why. Results wait in an outbox when there is no signal. The app keeps a
running total of the cash the driver must hand in.

Ứng dụng điện thoại cho tài xế giao hàng. Ứng dụng sắp các điểm giao trong ngày theo thứ tự đi ngắn và hiện
trên bản đồ. Tại mỗi điểm, tài xế ghi bằng chứng giao hàng: ai nhận, chữ ký và tiền thu hộ. Nếu không giao
được, tài xế ghi lý do. Kết quả chờ trong hộp thư đi khi mất sóng. Ứng dụng cộng dồn số tiền thu hộ tài xế cần
nộp lại.

The courier, driver, recipients and addresses are invented (DỮ LIỆU MẪU).

## Why

Small courier and shop delivery teams often hand drivers a printed list in the order the orders came in. The
driver works out the route alone, gets signatures on paper, and settles cash at the end of the day from
memory. This demo shows the core of a driver app: a sensible order, proof the office can see, and cash that
adds up. It is built with Expo (React Native) for iOS and Android.

## Run it

Node 24 or later.

```sh
npm install
npm start             # Expo dev server: scan the QR code with Expo Go, or press w for a browser
npm test              # 8 tests
npm run check         # type check
npm run route-check   # compare the planner with the best possible order
npm run export        # build the iOS, Android and web bundles into dist/
```

The app opens mid-morning: 10 stops planned, 3 delivered, 1 failed (no answer), and the next stop marked.
Open it, choose **Delivered**, type a name, sign with a finger (or the mouse) and confirm. Tap the green
**Online** pill first to see the result wait in the outbox. Handle a stop out of order and **Re-plan from where
I am** appears if it would shorten the rest of the day. The outbox screen has **Reset the sample data**.

In the browser build, `?lang=en`, `?offline=1`, `?screen=stop&stop=L-2309` and `?screen=shift` open a given
state.

## How it works

**Route order** (`src/route.ts`). Nearest neighbour gives a first order. 2-opt (reverse a stretch of the
route) and Or-opt (move a run of 1 to 3 stops) then improve it until no move makes it shorter. Local moves
can get stuck, so the planner starts from 10 different first orders and keeps the shortest. The route starts at the
depot, or at the last stop reached when re-planning, and ends back at the depot. Distances are straight lines
on the demo's flat map. A real app gets road distances and times from a routing engine (OSRM, GraphHopper or
a maps API) and feeds them to the same planner.

**Proof of delivery** (`src/delivery.ts`). The driver can confirm only with a recipient's name, a signature
with enough ink to be more than a tap or a scratch, and, for cash on delivery, a tick for the cash. A failed
delivery needs one of four reasons. The signature is kept as strokes and drawn as an SVG path.

**Cash** is recomputed from the stops every time: collected, going back to the depot with failed parcels,
and still out. The three always add up to the day's total.

**Offline**: results are saved on the phone at once (AsyncStorage). They go to the office in order, with
growing retry delays, and a retry after a lost reply never creates a second record. The outbox code is the
same as the field-app demo's.

## Measured

Apple M2, Node 24, Expo SDK 58, 23 December 2026.

`npm run route-check`, against trying every possible order:

| Stops | Round trips from the depot: optimal | Open routes, from a stop back to the depot: optimal | Worst gap (open routes) | Planning time (open routes) |
| --- | --- | --- | --- | --- |
| 5 | 200/200 | 199/200 | 2.14% | 0.2 ms |
| 6 | 200/200 | 200/200 | 0.00% | 0.4 ms |
| 7 | 200/200 | 196/200 | 2.46% | 0.7 ms |
| 8 | 200/200 | 198/200 | 1.34% | 1.2 ms |
| 9 | 50/50 | 50/50 | 0.00% | 1.7 ms |

The worst gaps are on open routes; every round trip was optimal. The first version (nearest neighbour and
2-opt only) was optimal on 158 of 200 eight-stop days, with a worst gap of 11%. Or-opt and multiple starts
closed that gap. On the demo day, the planned order is **30.6 km against 69.1 km** in the order received,
56% shorter. 40 random stops plan in about 175 ms.

- `npm test`: 8 tests pass, covering the planner against brute force, proof rules, cash totals,
  re-planning, the offline outbox, and saved data.
- `npm run export` builds the iOS and Android bundles (Hermes bytecode, 1.8 MB each) and the web bundle
  (145 KB of JavaScript, gzipped).
- In Chrome at 390 × 844 with touch events, the web build was driven through a delivery offline, with a
  signature drawn by touch. The result waited in the outbox, then synced when the network came back (office
  count 4 to 5). Cash went from 1,200,000 ₫ to 1,340,000 ₫ collected, with 480,000 ₫ going back and 610,000 ₫
  still out, out of 2,430,000 ₫. A failed stop and the re-plan (23.9 km left down to 19.4 km) were also
  checked, in both languages. No requests left the page's own server.

**Not tested on a phone or simulator.** This machine has no Xcode or Android SDK. The native bundles compile,
and the screens were checked in the web build at phone size. Signing inside a scrolling screen in particular
needs checking on real devices with Expo Go or a development build.

## Not included

- **Sign-in, a server and dispatch.** Assigning stops to drivers, live driver location, and customer
  tracking links all need a backend.
- Road distances, time windows ("deliver before 11:00"), vehicle capacity, and photos of the delivered
  parcel. Time windows and capacity change the planning problem. Open-source solvers such as VROOM handle them.
- Opening the maps app for turn-by-turn directions. A real app hands each stop to Google Maps or Apple Maps.
- `npm audit` reports advisories in two places. Expo's command-line build tools (`plist`, `minimatch`) parse
  the project's own config files at build time and are not in the app. `css-what` and `domutils` come with
  react-native-svg and are used only by its parsers for SVG and CSS documents (`SvgXml`, `SvgCss`). The app
  never calls those. npm's only offered fixes are downgrades of Expo and react-native-svg by several major
  versions.

## Licence

MIT. See [LICENSE](../LICENSE).
