/**
 * Orders, refund requests, hand-offs and the audit log, in SQLite (built into Node 24).
 * The rules that matter live here, not in the prompt: who may see an order, what can be cancelled, what can be
 * refunded and for how much. The model can ask; this code decides.
 */
import { DatabaseSync } from 'node:sqlite'
import { ORDERS, RETURN_DAYS, type SeedOrder } from './shop.ts'

export interface Order {
  code: string
  status: 'processing' | 'shipping' | 'delivered' | 'cancelled'
  orderedAt: string
  deliveredAt: string | null
  eta: string | null
  payment: SeedOrder['payment']
  items: { line: number; name: string; en: string; price: number; quantity: number }[]
  events: { date: string; vi: string; en: string }[]
  total: number
}

export interface Refund {
  id: number
  orderCode: string
  lines: number[]
  amount: number
  reason: string
  status: 'pending' | 'approved' | 'rejected'
  createdAt: string
  decidedAt: string | null
}

export interface AuditEntry {
  id: number
  session: string
  at: string
  tool: string
  args: unknown
  outcome: string
}

/** Today's date in Vietnam (UTC+7) as YYYY-MM-DD. */
export function vietnamDate(now = Date.now()): string {
  return new Date(now + 7 * 3600_000).toISOString().slice(0, 10)
}

export function addDays(date: string, days: number): string {
  return new Date(Date.parse(`${date}T00:00:00Z`) + days * 86_400_000).toISOString().slice(0, 10)
}

export const daysBetween = (from: string, to: string): number => Math.round((Date.parse(to) - Date.parse(from)) / 86_400_000)

export type Outcome<T> = { ok: true; value: T } | { ok: false; error: string; detail?: Record<string, unknown> }

export class Store {
  readonly db: DatabaseSync
  readonly today: string

  constructor(path = ':memory:', today = vietnamDate()) {
    this.today = today
    this.db = new DatabaseSync(path)
    this.db.exec(`
      CREATE TABLE IF NOT EXISTS orders (code TEXT PRIMARY KEY, phone TEXT NOT NULL, status TEXT NOT NULL, data TEXT NOT NULL);
      CREATE TABLE IF NOT EXISTS refunds (id INTEGER PRIMARY KEY, order_code TEXT NOT NULL, lines TEXT NOT NULL,
        amount INTEGER NOT NULL, reason TEXT NOT NULL, status TEXT NOT NULL, created_at TEXT NOT NULL, decided_at TEXT);
      CREATE TABLE IF NOT EXISTS tickets (id INTEGER PRIMARY KEY, session TEXT NOT NULL, summary TEXT NOT NULL, created_at TEXT NOT NULL);
      CREATE TABLE IF NOT EXISTS audit (id INTEGER PRIMARY KEY, session TEXT NOT NULL, at TEXT NOT NULL, tool TEXT NOT NULL,
        args TEXT NOT NULL, outcome TEXT NOT NULL);
    `)
    if ((this.db.prepare('SELECT COUNT(*) AS n FROM orders').get() as { n: number }).n === 0) this.seed()
  }

  private seed(): void {
    const insert = this.db.prepare('INSERT INTO orders (code, phone, status, data) VALUES (?, ?, ?, ?)')
    for (const o of ORDERS) {
      const items = o.items.map((item, i) => ({ line: i + 1, ...item }))
      const order: Order = {
        code: o.code,
        status: o.status,
        orderedAt: addDays(this.today, o.orderedDay),
        deliveredAt: o.deliveredDay === undefined ? null : addDays(this.today, o.deliveredDay),
        eta: o.etaDay === undefined ? null : addDays(this.today, o.etaDay),
        payment: o.payment,
        items,
        events: o.events.map((e) => ({ date: addDays(this.today, e.day), vi: e.vi, en: e.en })),
        total: items.reduce((sum, item) => sum + item.price * item.quantity, 0),
      }
      insert.run(o.code, o.phone, o.status, JSON.stringify(order))
      if (o.pendingRefund) this.insertRefund(order, o.pendingRefund.lines, o.pendingRefund.reason)
    }
  }

  /** The order, only if the last four digits of the phone match. Unknown order and wrong phone look the same. */
  verify(code: string, phoneLast4: string): Order | null {
    const row = this.db.prepare('SELECT phone, status, data FROM orders WHERE code = ?').get(normaliseCode(code)) as
      | { phone: string; status: Order['status']; data: string }
      | undefined
    if (!row || !/^\d{4}$/.test(phoneLast4.trim()) || !row.phone.endsWith(phoneLast4.trim())) return null
    return { ...(JSON.parse(row.data) as Order), status: row.status }
  }

  order(code: string): Order | null {
    const row = this.db.prepare('SELECT status, data FROM orders WHERE code = ?').get(normaliseCode(code)) as
      | { status: Order['status']; data: string }
      | undefined
    return row ? { ...(JSON.parse(row.data) as Order), status: row.status } : null
  }

  cancel(code: string): Outcome<Order> {
    const order = this.order(code)
    if (!order) return { ok: false, error: 'not_found' }
    if (order.status !== 'processing') return { ok: false, error: 'cannot_cancel', detail: { status: order.status } }
    this.db.prepare("UPDATE orders SET status = 'cancelled' WHERE code = ?").run(order.code)
    return { ok: true, value: { ...order, status: 'cancelled' } }
  }

  refunds(orderCode?: string): Refund[] {
    const rows = (
      orderCode
        ? this.db.prepare('SELECT * FROM refunds WHERE order_code = ? ORDER BY id').all(normaliseCode(orderCode))
        : this.db.prepare('SELECT * FROM refunds ORDER BY id DESC').all()
    ) as Record<string, unknown>[]
    return rows.map((r) => ({
      id: Number(r.id),
      orderCode: String(r.order_code),
      lines: JSON.parse(String(r.lines)) as number[],
      amount: Number(r.amount),
      reason: String(r.reason),
      status: r.status as Refund['status'],
      createdAt: String(r.created_at),
      decidedAt: r.decided_at === null ? null : String(r.decided_at),
    }))
  }

  /**
   * Asks for a refund. Never pays anything: it creates a request that a person approves or rejects.
   * The amount is computed here from the order, whatever the customer or the model said.
   */
  requestRefund(code: string, lines: number[], reason: string): Outcome<Refund> {
    const order = this.order(code)
    if (!order) return { ok: false, error: 'not_found' }
    if (order.status !== 'delivered' || !order.deliveredAt) {
      return { ok: false, error: 'not_delivered', detail: { status: order.status } }
    }
    const age = daysBetween(order.deliveredAt, this.today)
    if (age > RETURN_DAYS) {
      return { ok: false, error: 'return_window_passed', detail: { deliveredAt: order.deliveredAt, days: age, limit: RETURN_DAYS } }
    }
    const wanted = [...new Set(lines)]
    if (!wanted.length) return { ok: false, error: 'lines_required' }
    const unknown = wanted.filter((line) => !order.items.some((item) => item.line === line))
    if (unknown.length) return { ok: false, error: 'unknown_lines', detail: { lines: unknown } }
    const taken = new Set(
      this.refunds(order.code)
        .filter((r) => r.status !== 'rejected')
        .flatMap((r) => r.lines),
    )
    const already = wanted.filter((line) => taken.has(line))
    if (already.length) return { ok: false, error: 'already_requested', detail: { lines: already } }
    const cleanReason = reason.trim().slice(0, 300)
    if (!cleanReason) return { ok: false, error: 'reason_required' }
    return { ok: true, value: this.insertRefund(order, wanted, cleanReason) }
  }

  private insertRefund(order: Order, lines: number[], reason: string): Refund {
    const amount = order.items.filter((item) => lines.includes(item.line)).reduce((sum, item) => sum + item.price * item.quantity, 0)
    const result = this.db
      .prepare("INSERT INTO refunds (order_code, lines, amount, reason, status, created_at) VALUES (?, ?, ?, ?, 'pending', ?)")
      .run(order.code, JSON.stringify(lines), amount, reason, new Date().toISOString())
    return this.refunds(order.code).find((r) => r.id === Number(result.lastInsertRowid))!
  }

  /** Only staff reach this, through the staff screen. No tool calls it. */
  decideRefund(id: number, approve: boolean): Outcome<Refund> {
    const refund = this.refunds().find((r) => r.id === id)
    if (!refund) return { ok: false, error: 'not_found' }
    if (refund.status !== 'pending') return { ok: false, error: 'already_decided' }
    this.db
      .prepare('UPDATE refunds SET status = ?, decided_at = ? WHERE id = ?')
      .run(approve ? 'approved' : 'rejected', new Date().toISOString(), id)
    return { ok: true, value: this.refunds().find((r) => r.id === id)! }
  }

  handoff(session: string, summary: string): number {
    const result = this.db
      .prepare('INSERT INTO tickets (session, summary, created_at) VALUES (?, ?, ?)')
      .run(session, summary.trim().slice(0, 500) || '(no summary)', new Date().toISOString())
    return Number(result.lastInsertRowid)
  }

  tickets(): { id: number; session: string; summary: string; createdAt: string }[] {
    return (this.db.prepare('SELECT * FROM tickets ORDER BY id DESC').all() as Record<string, unknown>[]).map((r) => ({
      id: Number(r.id),
      session: String(r.session),
      summary: String(r.summary),
      createdAt: String(r.created_at),
    }))
  }

  log(session: string, tool: string, args: unknown, outcome: string): void {
    this.db
      .prepare('INSERT INTO audit (session, at, tool, args, outcome) VALUES (?, ?, ?, ?, ?)')
      .run(session, new Date().toISOString(), tool, JSON.stringify(args), outcome)
  }

  audit(limit = 50): AuditEntry[] {
    return (this.db.prepare('SELECT * FROM audit ORDER BY id DESC LIMIT ?').all(limit) as Record<string, unknown>[]).map((r) => ({
      id: Number(r.id),
      session: String(r.session),
      at: String(r.at),
      tool: String(r.tool),
      args: JSON.parse(String(r.args)),
      outcome: String(r.outcome),
    }))
  }
}

export function normaliseCode(code: string): string {
  return String(code).trim().toUpperCase().replace(/\s+/g, '')
}
