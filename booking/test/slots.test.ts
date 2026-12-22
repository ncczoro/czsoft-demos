import assert from 'node:assert/strict'
import { test } from 'node:test'
import { SERVICES } from '../src/clinic.ts'
import { escapeText, fold, toIcs } from '../src/ics.ts'
import { at, bookableDates, freeSlots, isDate, localDate, normalisePhone, openingHours } from '../src/slots.ts'

const [checkUp, scale, , whitening] = SERVICES
// Wednesday 23 December 2026, 07:00 in Vietnam.
const NOW = at('2026-12-23', '07:00')
const times = (slots: { start: number }[]) =>
  slots.map((slot) => new Date(slot.start + 7 * 3_600_000).toISOString().slice(11, 16))

test('opening hours follow the weekday, with lunch closed and holidays off', () => {
  assert.equal(openingHours('2026-12-24').length, 2) // Thursday: morning and afternoon
  assert.equal(openingHours('2026-12-26').length, 1) // Saturday: morning only
  assert.equal(openingHours('2026-12-27').length, 0) // Sunday
  assert.equal(openingHours('2027-01-01').length, 0) // New Year's Day
  assert.equal(openingHours('2026-02-30').length, 0) // not a date
})

test('slots never run into lunch or past closing time', () => {
  const slots = times(freeSlots('2026-12-24', scale, [], NOW))
  assert.equal(slots[0], '08:00')
  assert.ok(slots.includes('11:15') && !slots.includes('11:30'), '45 minutes from 11:30 would end after 12:00')
  assert.ok(slots.includes('13:30') && slots.includes('18:15') && !slots.includes('18:30'))
  assert.ok(slots.every((time) => Number(time.slice(3)) % 15 === 0))
})

test('a booking needs two hours notice', () => {
  const today = times(freeSlots('2026-12-23', checkUp, [], at('2026-12-23', '10:05')))
  assert.equal(today[0], '13:30', '12:05 is the earliest, and the clinic is closed until 13:30')
})

test('a slot stays open while any qualified person is free', () => {
  const start = at('2026-12-24', '09:00')
  const busyA = [{ staffId: 'bs-a', start, end: start + 3_600_000 }]
  assert.deepEqual(freeSlots('2026-12-24', checkUp, busyA, NOW).find((slot) => slot.start === start)?.staffIds, ['bs-b'])
  // Only BS. Mẫu A does whitening, so the same booking closes that slot.
  assert.equal(freeSlots('2026-12-24', whitening, busyA, NOW).find((slot) => slot.start === start), undefined)
  // 90 minutes from 08:00 would overlap 09:00 too.
  assert.equal(times(freeSlots('2026-12-24', whitening, busyA, NOW))[0], '10:00')
})

test('dates are counted in Vietnam time and cross the new year', () => {
  assert.equal(localDate(Date.parse('2026-12-31T17:30:00Z')), '2027-01-01')
  const dates = bookableDates(NOW)
  assert.equal(dates.length, 14)
  assert.equal(dates[0], '2026-12-23')
  assert.ok(dates.includes('2027-01-01'))
  assert.ok(isDate('2027-01-05') && !isDate('2027-13-01') && !isDate('5/1/2027'))
})

test('Vietnamese mobile numbers are cleaned up or refused', () => {
  assert.equal(normalisePhone('090 000 0001'), '0900000001')
  assert.equal(normalisePhone('+84 912 345 678'), '0912345678')
  assert.equal(normalisePhone('0212345678'), null) // landline prefix
  assert.equal(normalisePhone('09123'), null)
})

test('the calendar invite follows RFC 5545', () => {
  const ics = toIcs({
    uid: 'ABC234@booking.demo.czsoft',
    start: at('2026-12-24', '09:00'),
    end: at('2026-12-24', '09:30'),
    stamp: NOW,
    summary: 'Khám tổng quát – PHÒNG KHÁM NHA KHOA MẪU D (DỮ LIỆU MẪU)',
    location: 'Số 1 Đường Mẫu, Quận Mẫu, TP. Hồ Chí Minh',
    description: 'Mã lịch hẹn; xin đến sớm 10 phút',
  })
  assert.ok(ics.includes('DTSTART:20261224T020000Z'), 'stored in UTC: 09:00 in Vietnam is 02:00Z')
  assert.ok(ics.split('\r\n').every((line) => Buffer.byteLength(line) <= 75), 'no line over 75 bytes')
  assert.ok(!/[^\r]\n/.test(ics), 'every line ends in CRLF')
  assert.ok(ics.includes('LOCATION:Số 1 Đường Mẫu\\, Quận Mẫu\\, TP. Hồ Chí Minh'))
  assert.equal(escapeText('a;b,c\\d\ne'), 'a\\;b\\,c\\\\d\\ne')
  // Folding keeps multi-byte letters whole and the text intact.
  const long = 'SUMMARY:' + 'Đặt lịch '.repeat(20)
  assert.equal(fold(long).replace(/\r\n /g, ''), long)
})
