# Appointment booking · Đặt lịch hẹn

Online booking for a small clinic. Customers pick a service, a day and a free time, and get a booking code and a
calendar file. Staff see each doctor's day. Two people can never book the same doctor at the same time.

Đặt lịch trực tuyến cho một phòng khám nhỏ. Khách chọn dịch vụ, ngày và giờ còn trống, nhận mã lịch hẹn và tệp
lịch. Nhân viên xem lịch từng bác sĩ trong ngày. Hai người không bao giờ đặt trùng một giờ của cùng một bác sĩ.

## Why

Clinics, spas and salons take bookings by phone and Zalo messages, then copy them into a notebook. A booking
page fills the gaps between calls, never double-books, and sends the customer a calendar reminder. This demo is
the core of one: the rules about time that are easy to get wrong.

## Run it

Node 24 or later. No dependencies at run time: storage is Node's built-in SQLite.

```sh
npm install        # TypeScript and type definitions only
npm start          # http://127.0.0.1:4502, with invented bookings on the first open days
npm test           # 14 tests
npm run check      # type check
```

Bookings are kept in `data/booking.db`. Delete it to start again.

## The rules it follows

- **Opening hours per weekday**, with lunch closed (12:00–13:30), Saturday mornings only, Sundays and New
  Year's Day closed. An appointment never runs into lunch or past closing: 45 minutes cannot start at 11:30.
- **Slots every 15 minutes**, at least **2 hours' notice**, up to **14 days ahead**.
- **Who can do what:** both doctors do check-ups, scaling and fillings; only one does whitening. A slot stays
  open while anyone qualified is free, and the booking goes to the first of them.
- **No double booking:** checking a slot and saving the booking happen in one SQLite transaction
  (`BEGIN IMMEDIATE`). The server also re-checks that the time is a real slot, so a hand-made request for
  08:01 or a Sunday is refused.
- **Vietnam time** (UTC+7, no daylight saving) for every date and time, whatever the visitor's own time zone.
- **Vietnamese mobile numbers:** 10 digits starting 03, 05, 07, 08 or 09; `+84` and spaces are accepted.
- **Calendar invite** (`.ics`, RFC 5545): times in UTC, long lines folded without splitting Vietnamese
  letters, a reminder 2 hours before. This is the standard format calendar apps import; the demo has not been
  tested in each app.

Change the clinic, services, staff and hours in `src/clinic.ts`.

## Measured

Apple M2, Node 24, 23 December 2026 (`npm test`).

- **20 requests at once for the last free slot: exactly 1 booked, 19 told it was taken.**
- The page is **4.3 KB** of JavaScript and **1.6 KB** of CSS, gzipped, with no framework.
- No requests leave the page's own server (Chrome DevTools network log).

## Not included

- **Login for staff.** The schedule shows customers' phone numbers, so a real deployment puts it behind a
  login (and HTTPS). Anyone with a booking code can cancel that booking.
- Reminders by SMS or Zalo (ZNS), deposits, and moving a booking. Each is an integration with a provider the
  business already uses.

## Sample data

The clinic, doctors and customers are invented and marked "MẪU"; phone numbers are `09000000xx`.

## Stack

TypeScript run directly by Node 24, `node:http`, `node:sqlite`, `node:test`. The page is plain JavaScript and
CSS. iCalendar is written by hand in about 60 lines (`src/ics.ts`) rather than with a library: one event needs
no dependencies.
