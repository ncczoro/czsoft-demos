/** Orders and sold-out dishes in SQLite (built into Node 24). Prices always come from the menu, never the browser. */
import { mkdirSync } from 'node:fs'
import { dirname } from 'node:path'
import { DatabaseSync } from 'node:sqlite'
import { dishById, MENU, type Status } from './menu.ts'

export interface Line {
  dishId: string
  quantity: number
  note: string
  price: number
}

export interface Order {
  id: number
  table: number
  status: Status
  lines: Line[]
  total: number
  createdAt: number
  updatedAt: number
}

export type OrderProblem = 'empty' | 'dish' | 'sold-out' | 'quantity' | 'note'

export class Store {
  readonly db: DatabaseSync

  constructor(path: string) {
    if (path !== ':memory:') mkdirSync(dirname(path), { recursive: true })
    this.db = new DatabaseSync(path)
    this.db.exec(`
      CREATE TABLE IF NOT EXISTS orders (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        table_no INTEGER NOT NULL,
        status TEXT NOT NULL DEFAULT 'new',
        lines TEXT NOT NULL,
        total INTEGER NOT NULL,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
      );
      CREATE TABLE IF NOT EXISTS sold_out (dish_id TEXT PRIMARY KEY);
    `)
  }

  soldOut(): string[] {
    return this.db.prepare('SELECT dish_id FROM sold_out').all().map((row) => String(row.dish_id))
  }

  setSoldOut(dishId: string, soldOut: boolean): boolean {
    if (!dishById(dishId)) return false
    this.db.prepare(soldOut ? 'INSERT OR IGNORE INTO sold_out VALUES (?)' : 'DELETE FROM sold_out WHERE dish_id = ?').run(dishId)
    return true
  }

  /** Checks every line against the menu, then saves the order with the menu's prices. */
  place(table: number, items: { dishId: string; quantity: number; note?: string }[], now: number): Order | OrderProblem {
    if (!Array.isArray(items) || items.length === 0 || items.length > 30) return 'empty'
    const soldOut = new Set(this.soldOut())
    const lines: Line[] = []
    for (const item of items) {
      const dish = dishById(String(item?.dishId))
      if (!dish) return 'dish'
      if (soldOut.has(dish.id)) return 'sold-out'
      if (!Number.isInteger(item.quantity) || item.quantity < 1 || item.quantity > 20) return 'quantity'
      const note = String(item.note ?? '').trim()
      if (note.length > 60) return 'note'
      lines.push({ dishId: dish.id, quantity: item.quantity, note, price: dish.price })
    }
    const total = lines.reduce((sum, line) => sum + line.quantity * line.price, 0)
    const result = this.db
      .prepare('INSERT INTO orders (table_no, lines, total, created_at, updated_at) VALUES (?, ?, ?, ?, ?)')
      .run(table, JSON.stringify(lines), total, now, now)
    return this.get(Number(result.lastInsertRowid))!
  }

  get(id: number): Order | undefined {
    const row = this.db.prepare('SELECT * FROM orders WHERE id = ?').get(id)
    return row ? toOrder(row) : undefined
  }

  setStatus(id: number, status: Status, now: number): Order | undefined {
    this.db.prepare('UPDATE orders SET status = ?, updated_at = ? WHERE id = ?').run(status, now, id)
    return this.get(id)
  }

  /** Orders the kitchen still has to deal with, oldest first. */
  open(): Order[] {
    return this.db.prepare("SELECT * FROM orders WHERE status != 'served' ORDER BY id").all().map(toOrder)
  }

  forTable(table: number, since: number): Order[] {
    return this.db.prepare('SELECT * FROM orders WHERE table_no = ? AND created_at >= ? ORDER BY id').all(table, since).map(toOrder)
  }
}

function toOrder(row: Record<string, unknown>): Order {
  return {
    id: Number(row.id),
    table: Number(row.table_no),
    status: String(row.status) as Status,
    lines: JSON.parse(String(row.lines)),
    total: Number(row.total),
    createdAt: Number(row.created_at),
    updatedAt: Number(row.updated_at),
  }
}

export { MENU }
