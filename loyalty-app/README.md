# Member card app · Ứng dụng thẻ thành viên

A loyalty app for a coffee chain. Members show a QR code at the counter to collect points. The code changes
every 30 seconds, so a screenshot shared in a group chat stops working. Points depend on the member's tier,
last 12 months and are spent oldest first. Members can redeem rewards and see every point earned, spent or
expired.

Ứng dụng khách hàng thân thiết cho một chuỗi cà phê. Thành viên đưa mã QR cho thu ngân để tích điểm. Mã đổi
mỗi 30 giây, nên ảnh chụp màn hình gửi vào nhóm chat sẽ không dùng được. Điểm nhân theo hạng, giữ 12 tháng và
được dùng theo thứ tự cũ trước. Thành viên đổi quà và xem lại từng điểm đã cộng, đã dùng hay đã hết hạn.

The chain, member and purchases are invented (DỮ LIỆU MẪU).

## Why

Paper stamp cards get lost, and a static barcode in an app can be copied: one screenshot can collect points for
a whole office. Members also want to know when points expire before they lose them. This demo is the core of a
member app: a card code that cannot be replayed, and points arithmetic that a member can check line by line.
It is built with Expo (React Native) for iOS and Android.

## Run it

Node 24 or later.

```sh
npm install
npm start          # Expo dev server: scan the QR code with Expo Go, or press w for a browser
npm test           # 8 tests
npm run check      # type check
npm run export     # build the iOS, Android and web bundles into dist/
```

The app opens with 14 months of visits: Silver tier, 493 points, 25 of them expiring within a month, and two
small lots that already expired. The **Counter (simulated)** tab plays the cashier, so one device is enough.
It scans the live code, then tries the same code again, a screenshot from 2 minutes earlier and a code with the
member number edited. **Reset the sample data** is at the bottom of that tab.

In the browser build, `?lang=en` and `?tab=rewards|history|counter` open a given screen.

## How it works

**The card code** is `CZK1.<member>.<time step>.<signature>`. The signature is HMAC-SHA-256 over the member
number and the 30-second time step, made with a secret shared by the phone and the chain's server. The counter
accepts the current step and one either side, to allow for phone clocks that drift, so a code works for about
a minute at most. Each code is accepted once. Editing any part breaks the signature. The phone needs no
network to show a valid code.

SHA-256 and HMAC are written in plain TypeScript (`src/sha256.ts`), because React Native has no synchronous
crypto. The tests compare them with Node's `crypto` across block boundaries, Vietnamese text, emoji and keys
longer than a block. In Chrome, the QR code on screen was read back with the browser's barcode detector and
matched the code the counter checks.

**Points** (`src/points.ts`) are worked out from a ledger of purchases and redemptions, never stored as a
running total:

- 1 point per 10,000 ₫, times 1, 1.25 or 1.5 for Bronze, Silver or Gold, rounded down to whole points.
- The tier comes from spending in the last 12 months: Silver from 2,000,000 ₫, Gold from 5,000,000 ₫. The
  purchase that crosses a threshold earns at the old rate, and the new rate starts with the next purchase.
- Each purchase's points expire 365 days later. Redemptions spend the oldest points first, so points about to
  expire are used before newer ones.
- A redemption that would overdraw the balance is refused.

## Measured

Apple M2, Node 24, Expo SDK 58, 23 December 2026.

- `npm test`: 8 tests pass, covering the hash and HMAC, the code's lifetime, replay and tampering, points and
  rounding, tier changes, oldest-first spending and expiry, the sample history, and saved data.
- `npm run export` builds the iOS and Android bundles (Hermes bytecode, 1.8 MB each) and the web bundle
  (145 KB of JavaScript, gzipped).
- In Chrome at 390 × 844, the web build was driven through every tab in both languages. Redeeming a coffee
  took the balance from 493 to 433, and spent the 25 expiring points first. A scan at the counter added 10
  points for 85,000 ₫ at Silver. The repeated, old and edited codes were each refused with the right reason. No
  requests left the page's own server.

**Not tested on a phone or simulator.** This machine has no Xcode or Android SDK. The native bundles compile,
and the screens were checked in the web build at phone size. Before release, run it on real devices with Expo
Go or a development build, and scan the code with a real counter scanner.

## Not included

- **Sign-in and a server.** In a real app the secret is issued at sign-in and kept in the phone's secure
  storage (`expo-secure-store`). The server holds the ledger and the list of used codes, and checks codes
  as the simulated counter does here. A member who loses their phone gets a new secret.
- Push reminders before points expire, birthday rewards, gift cards, and a POS integration.
- `npm audit` reports advisories in two places. Expo's command-line build tools (`plist`, `minimatch`) parse
  the project's own config files at build time and are not in the app. `css-what` and `domutils` come with
  react-native-svg and are used only by its parsers for SVG and CSS documents (`SvgXml`, `SvgCss`). The app
  never calls those; it draws the QR code from its own shapes. npm's only offered fixes are downgrades of Expo
  and react-native-svg by several major versions.

## Licence

MIT. See [LICENSE](../LICENSE).
