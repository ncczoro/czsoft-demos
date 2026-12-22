/** The booking API and the page, on node:http. Run: npm start */
import { existsSync, readFileSync } from 'node:fs'
import { createServer as createHttpServer, type IncomingMessage, type ServerResponse } from 'node:http'
import { extname, join } from 'node:path'
import { CLINIC, SERVICES, STAFF } from './clinic.ts'
import { toIcs } from './ics.ts'
import { at, bookableDates, freeSlots, isDate, localDate, normalisePhone, openingHours } from './slots.ts'
import { serviceById, Store, type Booking } from './store.ts'

const TYPES: Record<string, string> = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.css': 'text/css; charset=utf-8' }

function send(res: ServerResponse, status: number, body: unknown, type = 'application/json; charset=utf-8', extra: Record<string, string> = {}) {
  res.writeHead(status, { 'content-type': type, 'cache-control': 'no-store', 'x-content-type-options': 'nosniff', ...extra })
  res.end(typeof body === 'string' || Buffer.isBuffer(body) ? body : JSON.stringify(body))
}

async function readJson(req: IncomingMessage): Promise<Record<string, unknown> | null> {
  let body = ''
  for await (const chunk of req) {
    body += chunk
    if (body.length > 4096) return null
  }
  try {
    const value = JSON.parse(body)
    return value && typeof value === 'object' ? value : null
  } catch {
    return null
  }
}

const staffName = (id: string) => STAFF.find((person) => person.id === id)?.name ?? id

function publicBooking(booking: Booking) {
  const service = serviceById(booking.serviceId)!
  return { code: booking.code, service: service.id, start: booking.start, end: booking.end, staff: staffName(booking.staffId), name: booking.name, cancelled: booking.cancelled }
}

export function createServer(store: Store, publicDir: string, clock: () => number = Date.now) {
  return createHttpServer(async (req, res) => {
    const url = new URL(req.url ?? '/', 'http://localhost')
    const now = clock()
    try {
      if (req.method === 'GET' && url.pathname === '/api/clinic') {
        return send(res, 200, {
          name: CLINIC.name,
          address: CLINIC.address,
          services: SERVICES,
          dates: bookableDates(now).map((date) => ({ date, open: openingHours(date).length > 0 })),
        })
      }
      if (req.method === 'GET' && url.pathname === '/api/slots') {
        const service = serviceById(url.searchParams.get('service') ?? '')
        const date = url.searchParams.get('date') ?? ''
        if (!service || !isDate(date)) return send(res, 400, { error: 'query' })
        const slots = freeSlots(date, service, store.busy(at(date, '00:00'), at(date, '23:59')), now)
        return send(res, 200, { date, service: service.id, slots: slots.map((slot) => slot.start) })
      }
      if (req.method === 'POST' && url.pathname === '/api/bookings') {
        const body = await readJson(req)
        if (!body) return send(res, 400, { error: 'body' })
        const service = serviceById(String(body.service ?? ''))
        if (!service) return send(res, 400, { error: 'service' })
        const start = Number(body.start)
        const date = Number.isFinite(start) ? localDate(start) : ''
        // The start must be a real slot: on the grid, inside opening hours, after the notice period.
        if (!date || !bookableDates(now).includes(date) || !freeSlots(date, service, [], now).some((slot) => slot.start === start)) {
          return send(res, 400, { error: 'start' })
        }
        const name = String(body.name ?? '').trim()
        if (name.length < 2 || name.length > 80) return send(res, 400, { error: 'name' })
        const phone = normalisePhone(String(body.phone ?? ''))
        if (!phone) return send(res, 400, { error: 'phone' })
        const booking = store.book({ service, start, name, phone }, now)
        if (booking === 'taken') return send(res, 409, { error: 'taken' })
        return send(res, 201, publicBooking(booking))
      }
      const ics = url.pathname.match(/^\/api\/bookings\/([A-Z0-9]{6})\.ics$/)
      if (req.method === 'GET' && ics) {
        const booking = store.get(ics[1])
        if (!booking || booking.cancelled) return send(res, 404, { error: 'not-found' })
        const service = serviceById(booking.serviceId)!
        const body = toIcs({
          uid: `${booking.code}@booking.demo.czsoft`,
          start: booking.start,
          end: booking.end,
          stamp: booking.createdAt,
          summary: `${service.name.vi} – ${CLINIC.name}`,
          location: CLINIC.address,
          description: `Mã lịch hẹn / Booking code: ${booking.code}. ${staffName(booking.staffId)}.`,
        })
        return send(res, 200, body, 'text/calendar; charset=utf-8', { 'content-disposition': `attachment; filename="lich-hen-${booking.code}.ics"` })
      }
      const one = url.pathname.match(/^\/api\/bookings\/([A-Z0-9]{6})(\/cancel)?$/)
      if (one && req.method === 'GET' && !one[2]) {
        const booking = store.get(one[1])
        return booking ? send(res, 200, publicBooking(booking)) : send(res, 404, { error: 'not-found' })
      }
      if (one && req.method === 'POST' && one[2]) {
        return store.cancel(one[1]) ? send(res, 200, { cancelled: true }) : send(res, 404, { error: 'not-found' })
      }
      if (req.method === 'GET' && url.pathname === '/api/schedule') {
        const date = url.searchParams.get('date') ?? localDate(now)
        if (!isDate(date)) return send(res, 400, { error: 'date' })
        const day = store.between(at(date, '00:00'), at(date, '23:59'))
        return send(res, 200, {
          date,
          staff: STAFF.map((person) => ({
            name: person.name,
            bookings: day.filter((b) => b.staffId === person.id).map((b) => ({ ...publicBooking(b), phone: b.phone })),
          })),
        })
      }
      if (req.method === 'GET' && /^\/([\w-]+\.\w+)?$/.test(url.pathname)) {
        const file = join(publicDir, url.pathname === '/' ? 'index.html' : url.pathname.slice(1))
        if (existsSync(file) && TYPES[extname(file)]) return send(res, 200, readFileSync(file), TYPES[extname(file)])
      }
      return send(res, 404, { error: 'not-found' })
    } catch (error) {
      console.error(error)
      return send(res, 500, { error: 'server' })
    }
  })
}

/** A few invented bookings over the next open days, so the staff view is not empty. */
export function seed(store: Store, now: number): void {
  const names = ['Khách Mẫu An', 'Khách Mẫu Bình', 'Khách Mẫu Chi', 'Khách Mẫu Dũng', 'Khách Mẫu Hà', 'Khách Mẫu Khoa']
  let n = 0
  for (const date of bookableDates(now).filter((d) => openingHours(d).length > 0).slice(0, 6)) {
    for (const [i, service] of [SERVICES[0], SERVICES[2], SERVICES[1], SERVICES[0]].entries()) {
      const slots = freeSlots(date, service, store.busy(at(date, '00:00'), at(date, '23:59')), now)
      const slot = slots[(i * 7 + n) % Math.max(slots.length, 1)]
      if (slot) store.book({ service, start: slot.start, name: names[n % names.length], phone: `09000000${String(n).padStart(2, '0')}` }, now)
      n++
    }
  }
}

if (import.meta.main) {
  const root = join(import.meta.dirname, '..')
  const store = new Store(process.env.DB ?? join(root, 'data', 'booking.db'))
  if (store.count() === 0) seed(store, Date.now())
  const port = Number(process.env.PORT ?? 4502)
  createServer(store, join(root, 'public')).listen(port, '127.0.0.1', () => console.log(`Booking demo on http://127.0.0.1:${port}`))
}
