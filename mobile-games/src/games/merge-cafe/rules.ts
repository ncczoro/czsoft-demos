import { Rng } from '../../engine/rng.ts'

export const COLS = 5
export const ROWS = 5
export const TOP = 6

/** Chain 0 is drinks, chain 1 is bakes. Two of the same rank make one of the next. */
export interface Item {
  chain: 0 | 1
  rank: number
}
export interface Order {
  wants: Item[]
  guest: number
}
export interface State {
  board: (Item | null)[]
  /** At the counter now (three at most), then the queue behind them. */
  orders: Order[]
  queue: Order[]
  /** Turns left on the two machines. */
  beans: number
  served: number
  total: number
  tips: number
}

/** How many first-rank items one item is made of. */
export const cost = (item: Item): number => 2 ** (item.rank - 1)

export function start(day: number): State {
  const rng = new Rng(day * 77)
  const count = Math.min(4 + Math.floor(day / 2), 9)
  const highest = Math.min(3 + Math.floor(day / 3), TOP)
  const queue: Order[] = Array.from({ length: count }, (_, i) => ({
    guest: rng.int(6),
    wants: Array.from({ length: i > 0 && rng.chance(0.45) ? 2 : 1 }, () => ({ chain: rng.int(2) as 0 | 1, rank: 2 + rng.int(highest - 1) })),
  }))
  const need = queue.flatMap((o) => o.wants).reduce((sum, item) => sum + cost(item), 0)
  const s: State = { board: Array.from({ length: COLS * ROWS }, () => null), orders: queue.splice(0, 3), queue, beans: Math.ceil(need * 1.12) + 2, served: 0, total: count, tips: 0 }
  return s
}

const like = (a: Item | null | undefined, b: Item) => !!a && a.chain === b.chain && a.rank === b.rank

/** Runs a machine. The item lands in the first free cell near the machine; -1 when there is no room or no beans. */
export function brew(s: State, chain: 0 | 1, rng: Rng): number {
  const free = s.board.map((item, i) => (item ? -1 : i)).filter((i) => i >= 0)
  if (!free.length || s.beans < 1) return -1
  s.beans--
  const cell = rng.pick(free)
  s.board[cell] = { chain, rank: rng.chance(0.1) ? 2 : 1 }
  return cell
}

/** Drops the item at a onto b: merges a pair, swaps two different items, or just moves. */
export function drop(s: State, a: number, b: number): 'merge' | 'move' | null {
  const item = s.board[a]
  const other = s.board[b]
  if (!item || a === b) return null
  if (like(other, item) && item.rank < TOP) {
    s.board[b] = { chain: item.chain, rank: item.rank + 1 }
    s.board[a] = null
    return 'merge'
  }
  s.board[a] = other ?? null
  s.board[b] = item
  return 'move'
}

/** The cells that would fill an order, or null when something is missing. */
export function filling(s: State, order: Order): number[] | null {
  const cells: number[] = []
  for (const want of order.wants) {
    const cell = s.board.findIndex((item, i) => like(item, want) && !cells.includes(i))
    if (cell < 0) return null
    cells.push(cell)
  }
  return cells
}

export function serve(s: State, at: number): number {
  const order = s.orders[at]
  const cells = order && filling(s, order)
  if (!cells) return 0
  for (const cell of cells) s.board[cell] = null
  const tip = order.wants.reduce((sum, item) => sum + item.rank * 5, 0)
  s.orders.splice(at, 1)
  if (s.queue.length) s.orders.push(s.queue.shift()!)
  s.served++
  s.tips += tip
  return tip
}

/** Can what is on the board, merged as far as needed, still fill one of the orders at the counter? */
export function hope(s: State): boolean {
  if (s.beans > 0) return true
  return s.orders.some((order) => {
    const have = [0, 1].map((chain) => Array.from({ length: TOP + 1 }, (_, rank) => s.board.filter((i) => i && i.chain === chain && i.rank === rank).length))
    const make = (chain: number, rank: number): boolean => {
      if (have[chain]![rank]!) return have[chain]![rank]!--, true
      return rank > 1 && make(chain, rank - 1) && make(chain, rank - 1)
    }
    return order.wants.every((want) => make(want.chain, want.rank))
  })
}
