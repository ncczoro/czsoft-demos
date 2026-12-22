# Field checklist app · Ứng dụng kiểm tra hiện trường

A phone app for staff who inspect shops and kitchens: today's visits, a checklist per site, readings with their
limits, and a required note for anything that fails. It keeps working with no signal. Finished checklists wait
in an outbox and go to head office, in order, when the phone is back online, and a retry never creates a
second copy.

Ứng dụng điện thoại cho nhân viên đi kiểm tra cửa hàng và bếp: lịch trong ngày, phiếu kiểm tra theo từng điểm,
số đo kèm ngưỡng cho phép, và bắt buộc ghi chú khi một mục không đạt. Ứng dụng vẫn chạy khi mất sóng. Phiếu đã
hoàn thành nằm trong hộp thư đi và được gửi về văn phòng theo đúng thứ tự khi có mạng lại, gửi lại không bao
giờ tạo bản trùng.

All companies, sites and notes are invented (DỮ LIỆU MẪU).

## Why

Inspections happen in basements, cold stores and kitchens where the signal drops. Paper forms get typed up
later, or lost; web forms lose what was typed when the connection goes. A field app has to save every answer on
the phone first and treat sending as a separate, retryable step. This demo is that core, built with Expo
(React Native) for iOS and Android.

## Run it

Node 24 or later.

```sh
npm install
npm start          # Expo dev server: scan the QR code with Expo Go, or press w for a browser
npm test           # 8 tests of the checklist, outbox and storage logic
npm run check      # type check
npm run export     # build the iOS, Android and web bundles into dist/
```

The app opens on a day already under way: one site sent at 08:52, one half done with a fridge reading out of
range, two not started. **Outbox → Reset the sample data** starts that day again.

To try it offline, tap the green **Online** pill: it turns red and nothing reaches head office. Finish a
checklist, open the outbox to watch the retries, then tap the pill again.

In the browser build, `?lang=en`, `?offline=1` and `?screen=job&job=J-1042` open a given state.

## How it works

- **Every answer is saved at once** to the phone's storage (AsyncStorage), as one JSON value, after each change.
  Closing the app or losing power keeps it. Unreadable saved data starts a fresh day instead of crashing.
- **A checklist cannot be finished** while an item is unanswered, a reading is not a number, or a failed item
  has no note. Readings accept `7,5` or `7.5` and a minus sign; each has its own limits (fridge 0 to 5 °C,
  freezer −30 to −18 °C).
- **The outbox keeps order.** Entries go oldest first, and one that fails stops the later ones, so head office
  never receives Tuesday's checklist before Monday's. Retries wait 5 s, 10 s, 20 s… up to 5 minutes. "Send
  now" and the network coming back skip the wait.
- **No duplicates.** Each finished checklist gets an id. If the office stores it but the reply is lost, the
  app retries with the same id and the office keeps one record. **Simulate a weak network** in the outbox
  drops half the replies so you can watch it happen.
- **Head office is simulated inside the app** (`src/headOffice.ts`) so the demo needs no server. A real one
  needs only one endpoint that stores a submission once per id.

The logic lives in plain TypeScript modules in `src/`, separate from the screens in `App.tsx`. The tests run
them directly with Node.

## Measured

Apple M2, Node 24, Expo SDK 58, 23 December 2026.

- `npm test`: 8 tests pass, covering offline ordering and backoff, a lost reply retried without a second
  record, a stuck entry blocking later ones, and restart with good and corrupt saved data.
- `npm run export` builds the iOS and Android bundles (Hermes bytecode, 1.6 MB each) and the web bundle
  (126 KB of JavaScript, gzipped).
- In Chrome at 390 × 844, the web build was driven through the whole flow: answer offline, finish, see the
  entry wait with its retry time, go online, see it sent and the office count go from 1 to 2. Answers and the
  chosen language survived a page reload. No requests left the page's own server.

**Not tested on a phone or simulator.** This machine has no Xcode or Android SDK. The native bundles compile,
and the screens were checked in the web build at phone size. Before using it in the field, run it on real
devices with Expo Go or a development build.

## Not included

- **Login, and a real head-office server.** A real app signs each staff member in and sends to an HTTPS API
  that stores each submission id once.
- Photos of problems, signatures, GPS check-in, assigning visits, and background sync while the app is closed
  (Expo's background task module can do the last).
- `npm audit` reports advisories in Expo's command-line build tools (`plist`, `minimatch`). They parse the
  project's own config files at build time and are not in the app. The only fix npm offers is downgrading
  Expo by six major versions.

## Licence

MIT. See [LICENSE](../LICENSE).
