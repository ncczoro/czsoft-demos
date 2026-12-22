import assert from 'node:assert/strict'
import type { AddressInfo } from 'node:net'
import { join } from 'node:path'
import { after, before, test } from 'node:test'
import { createServer, seed } from '../src/server.ts'
import { at } from '../src/slots.ts'
import { Store } from '../src/store.ts'

const NOW = at('2026-12-23', '07:00')
const store = new Store(':memory:')
const server = createServer(store, join(import.meta.dirname, '..', 'public'), () => NOW)
let base = ''

before(async () => {
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve))
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}`
})
after(() => server.close())

const post = (path: string, body: unknown) =>
  fetch(base + path, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) })
const book = (start: number, service = 'kham', phone = '0900000001') => post('/api/bookings', { service, start, name: 'Khách Mẫu', phone })

test('the clinic, its services and the next 14 days are listed', async () => {
  const clinic = await (await fetch(base + '/api/clinic')).json()
  assert.equal(clinic.services.length, 4)
  assert.equal(clinic.dates.length, 14)
  assert.equal(clinic.dates.find((d: { date: string }) => d.date === '2026-12-27').open, false)
})

test('a booking is made, shown, put in a calendar and cancelled', async () => {
  const start = at('2026-12-28', '08:00')
  const response = await book(start)
  assert.equal(response.status, 201)
  const booking = await response.json()
  assert.match(booking.code, /^[A-Z2-9]{6}$/)
  assert.equal((await (await fetch(`${base}/api/bookings/${booking.code}`)).json()).start, start)

  const ics = await fetch(`${base}/api/bookings/${booking.code}.ics`)
  assert.equal(ics.headers.get('content-type'), 'text/calendar; charset=utf-8')
  assert.match(await ics.text(), /DTSTART:20261228T010000Z/)

  const schedule = await (await fetch(`${base}/api/schedule?date=2026-12-28`)).json()
  assert.equal(schedule.staff[0].bookings[0].phone, '0900000001')

  assert.equal((await post(`/api/bookings/${booking.code}/cancel`, {})).status, 200)
  assert.equal((await post(`/api/bookings/${booking.code}/cancel`, {})).status, 404, 'cancelling twice')
  assert.equal((await fetch(`${base}/api/bookings/${booking.code}.ics`)).status, 404)
})

test('20 people asking for the last free slot at once: exactly one gets it', async () => {
  // Whitening needs BS. Mẫu A, the only one who does it.
  const start = at('2026-12-29', '14:00')
  const responses = await Promise.all(Array.from({ length: 20 }, () => book(start, 'tay-trang')))
  const statuses = responses.map((r) => r.status).sort()
  assert.deepEqual(statuses, [201, ...Array(19).fill(409)])
  const slots = await (await fetch(`${base}/api/slots?service=tay-trang&date=2026-12-29`)).json()
  assert.ok(!slots.slots.includes(start))
})

test('two doctors can take the same check-up slot, a third request cannot', async () => {
  const start = at('2026-12-30', '15:00')
  assert.equal((await book(start)).status, 201)
  assert.equal((await book(start)).status, 201)
  assert.equal((await book(start)).status, 409)
})

test('bad requests are refused with a reason', async () => {
  const reason = async (body: unknown) => (await (await post('/api/bookings', body)).json()).error
  const start = at('2026-12-31', '09:00')
  assert.equal(await reason({ service: 'x', start, name: 'Khách', phone: '0900000001' }), 'service')
  assert.equal(await reason({ service: 'kham', start: start + 60_000, name: 'Khách', phone: '0900000001' }), 'start')
  assert.equal(await reason({ service: 'kham', start: at('2026-12-27', '09:00'), name: 'Khách', phone: '0900000001' }), 'start')
  assert.equal(await reason({ service: 'kham', start: at('2027-03-01', '09:00'), name: 'Khách', phone: '0900000001' }), 'start')
  assert.equal(await reason({ service: 'kham', start: at('2026-12-23', '08:00'), name: 'Khách', phone: '0900000001' }), 'start')
  assert.equal(await reason({ service: 'kham', start, name: 'K', phone: '0900000001' }), 'name')
  assert.equal(await reason({ service: 'kham', start, name: 'Khách', phone: '12345' }), 'phone')
  assert.equal((await fetch(base + '/api/bookings', { method: 'POST', body: 'x'.repeat(5000) })).status, 400)
})

test('the page is served; other paths are not', async () => {
  const page = await fetch(base + '/')
  assert.equal(page.status, 200)
  assert.match(await page.text(), /<div id="app"><\/div>/)
  assert.equal((await fetch(base + '/app.js')).headers.get('content-type'), 'text/javascript; charset=utf-8')
  assert.equal((await fetch(base + '/../package.json')).status, 404)
  assert.equal((await fetch(base + '/nothing.js')).status, 404)
})

test('sample bookings fill the first open days without clashing', () => {
  const sample = new Store(':memory:')
  seed(sample, NOW)
  assert.equal(sample.count(), 24)
})
