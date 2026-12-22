/** Which start times are free for a service on a day, and who would do it. Pure functions: easy to test. */
import { CLINIC, STAFF, type Service, type Staff } from './clinic.ts'

const MINUTE = 60_000

export interface Busy {
  staffId: string
  start: number
  end: number
}

export interface Slot {
  start: number
  /** Staff free for the whole appointment, in the order they are offered. */
  staffIds: string[]
}

/** "2026-12-24" + "08:00" → epoch milliseconds, in the clinic's time zone. */
export function at(date: string, time: string, offset = CLINIC.offset): number {
  return Date.parse(`${date}T${time}:00${offset}`)
}

export function isDate(value: string): boolean {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return false
  const time = Date.parse(`${value}T00:00:00Z`)
  return !Number.isNaN(time) && new Date(time).toISOString().startsWith(value)
}

/** The calendar date of an instant in the clinic's time zone. */
export function localDate(time: number): string {
  return new Date(time + 7 * 60 * MINUTE).toISOString().slice(0, 10)
}

/** The days customers can choose from, starting today. */
export function bookableDates(now: number, days = CLINIC.days): string[] {
  const first = Date.parse(`${localDate(now)}T00:00:00Z`)
  return Array.from({ length: days }, (_, i) => new Date(first + i * 1440 * MINUTE).toISOString().slice(0, 10))
}

export function openingHours(date: string): [number, number][] {
  if (!isDate(date) || CLINIC.closed.includes(date)) return []
  const weekday = new Date(`${date}T00:00:00Z`).getUTCDay()
  return (CLINIC.hours[weekday] ?? []).map(([from, to]) => [at(date, from), at(date, to)])
}

const overlaps = (a: { start: number; end: number }, b: { start: number; end: number }) => a.start < b.end && b.start < a.end

export function freeStaff(start: number, service: Service, busy: Busy[], staff: Staff[] = STAFF): string[] {
  const wanted = { start, end: start + service.minutes * MINUTE }
  return staff
    .filter((person) => person.services.includes(service.id))
    .filter((person) => !busy.some((b) => b.staffId === person.id && overlaps(b, wanted)))
    .map((person) => person.id)
}

/** Start times on `date` when someone can do `service` without running past a break or closing time. */
export function freeSlots(date: string, service: Service, busy: Busy[], now: number, staff: Staff[] = STAFF): Slot[] {
  const earliest = now + CLINIC.noticeMinutes * MINUTE
  const slots: Slot[] = []
  for (const [open, close] of openingHours(date)) {
    for (let start = open; start + service.minutes * MINUTE <= close; start += CLINIC.step * MINUTE) {
      if (start < earliest) continue
      const staffIds = freeStaff(start, service, busy, staff)
      if (staffIds.length > 0) slots.push({ start, staffIds })
    }
  }
  return slots
}

/** Vietnamese mobile numbers: 10 digits starting 03, 05, 07, 08 or 09; "+84" and spaces are accepted. */
export function normalisePhone(input: string): string | null {
  const digits = input.replace(/[\s.()-]/g, '').replace(/^\+84/, '0')
  return /^0[35789]\d{8}$/.test(digits) ? digits : null
}
