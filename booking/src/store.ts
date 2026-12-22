/** Bookings in SQLite (built into Node 24). Checking a slot and saving it happen in one transaction. */
import { randomInt } from 'node:crypto'
import { mkdirSync } from 'node:fs'
import { dirname } from 'node:path'
import { DatabaseSync } from 'node:sqlite'
import { SERVICES, type Service } from './clinic.ts'
import { freeStaff, type Busy } from './slots.ts'

export interface Booking {
  code: string
  serviceId: string
  staffId: string
  start: number
  end: number
  name: string
  phone: string
  createdAt: number
  cancelled: boolean
}

const CODE_LETTERS = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789'

interface Row {
  code: string
  service_id: string
  staff_id: string
  start: number
  end: number
  name: string
  phone: string
  created_at: number
  cancelled: number
}

const toBooking = (row: Row): Booking => ({
  code: row.code,
  serviceId: row.service_id,
  staffId: row.staff_id,
  start: row.start,
  end: row.end,
  name: row.name,
  phone: row.phone,
  createdAt: row.created_at,
  cancelled: row.cancelled === 1,
})

export class Store {
  readonly db: DatabaseSync

  constructor(path: string) {
    if (path !== ':memory:') mkdirSync(dirname(path), { recursive: true })
    this.db = new DatabaseSync(path)
    this.db.exec(`
      CREATE TABLE IF NOT EXISTS bookings (
        code TEXT PRIMARY KEY,
        service_id TEXT NOT NULL,
        staff_id TEXT NOT NULL,
        start INTEGER NOT NULL,
        end INTEGER NOT NULL,
        name TEXT NOT NULL,
        phone TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        cancelled INTEGER NOT NULL DEFAULT 0
      );
      CREATE INDEX IF NOT EXISTS bookings_time ON bookings (start, end);
    `)
  }

  busy(from: number, to: number): Busy[] {
    return this.db
      .prepare('SELECT staff_id, start, end FROM bookings WHERE cancelled = 0 AND start < ? AND end > ?')
      .all(to, from)
      .map((row) => ({ staffId: String(row.staff_id), start: Number(row.start), end: Number(row.end) }))
  }

  /** Books the first free person for the slot, or returns "taken" if someone got there first. */
  book(input: { service: Service; start: number; name: string; phone: string }, now: number): Booking | 'taken' {
    const end = input.start + input.service.minutes * 60_000
    this.db.exec('BEGIN IMMEDIATE')
    try {
      const [staffId] = freeStaff(input.start, input.service, this.busy(input.start, end))
      if (!staffId) {
        this.db.exec('ROLLBACK')
        return 'taken'
      }
      const code = Array.from({ length: 6 }, () => CODE_LETTERS[randomInt(CODE_LETTERS.length)]).join('')
      this.db
        .prepare('INSERT INTO bookings (code, service_id, staff_id, start, end, name, phone, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)')
        .run(code, input.service.id, staffId, input.start, end, input.name, input.phone, now)
      this.db.exec('COMMIT')
      return { code, serviceId: input.service.id, staffId, start: input.start, end, name: input.name, phone: input.phone, createdAt: now, cancelled: false }
    } catch (error) {
      this.db.exec('ROLLBACK')
      throw error
    }
  }

  get(code: string): Booking | undefined {
    const row = this.db.prepare('SELECT * FROM bookings WHERE code = ?').get(code) as Row | undefined
    return row ? toBooking(row) : undefined
  }

  cancel(code: string): boolean {
    return Number(this.db.prepare('UPDATE bookings SET cancelled = 1 WHERE code = ? AND cancelled = 0').run(code).changes) === 1
  }

  between(from: number, to: number): Booking[] {
    return (this.db.prepare('SELECT * FROM bookings WHERE start >= ? AND start < ? ORDER BY start').all(from, to) as unknown as Row[]).map(toBooking)
  }

  count(): number {
    return Number(this.db.prepare('SELECT COUNT(*) AS n FROM bookings').get()!.n)
  }
}

export const serviceById = (id: string) => SERVICES.find((service) => service.id === id)
