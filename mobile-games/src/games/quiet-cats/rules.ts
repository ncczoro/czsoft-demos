import type { Rng } from '../../engine/rng.ts'

export interface State {
  cols: number
  rows: number
  cats: number
  cat: boolean[]
  open: boolean[]
  flag: boolean[]
  /** Set by the first tap, so that tap is always safe. */
  laid: boolean
}
export const SIZES = [
  { cols: 7, rows: 9, cats: 9 },
  { cols: 8, rows: 11, cats: 15 },
  { cols: 9, rows: 12, cats: 21 },
] as const

/** All eight neighbours. */
export function ring(i: number, cols: number, rows: number): number[] {
  const x = i % cols
  const y = Math.floor(i / cols)
  const out: number[] = []
  for (let dy = -1; dy <= 1; dy++) {
    for (let dx = -1; dx <= 1; dx++) if ((dx || dy) && x + dx >= 0 && y + dy >= 0 && x + dx < cols && y + dy < rows) out.push(i + dy * cols + dx)
  }
  return out
}
export const count = (s: State, i: number): number => ring(i, s.cols, s.rows).filter((c) => s.cat[c]).length

/** Opens a cell; an empty one opens everything around it. Returns the cells opened, in order. */
export function reveal(s: State, from: number): number[] {
  const out: number[] = []
  const queue = [from]
  for (const i of queue) {
    if (s.open[i] || s.flag[i]) continue
    s.open[i] = true
    out.push(i)
    if (!s.cat[i] && !count(s, i)) queue.push(...ring(i, s.cols, s.rows))
  }
  return out
}

/** Cells that must be safe and cells that must hold cats, worked out from the open numbers only. */
export function deduce(s: State): { safe: Set<number>; cats: Set<number> } {
  const safe = new Set<number>()
  const cats = new Set<number>()
  // Each open number says how many cats are among its closed neighbours. The whole board says it once more.
  const facts: { cells: Set<number>; n: number }[] = []
  const closed: number[] = []
  for (let i = 0; i < s.open.length; i++) {
    if (!s.open[i]) {
      closed.push(i)
      continue
    }
    const cells = ring(i, s.cols, s.rows).filter((c) => !s.open[c])
    if (cells.length) facts.push({ cells: new Set(cells), n: count(s, i) })
  }
  if (closed.length < 14) facts.push({ cells: new Set(closed), n: s.cats })
  for (let grew = true, rounds = 0; grew && rounds < 6; rounds++) {
    grew = false
    for (const f of facts) {
      for (const c of [...f.cells]) {
        if (safe.has(c)) f.cells.delete(c)
        else if (cats.has(c)) {
          f.cells.delete(c)
          f.n--
        }
      }
      if (!f.cells.size) continue
      if (f.n === 0 || f.n === f.cells.size) {
        for (const c of f.cells) (f.n ? cats : safe).add(c)
        f.cells.clear()
        grew = true
      }
    }
    // If one fact lies inside another, the rest of the larger one holds the difference.
    const live = facts.filter((f) => f.cells.size)
    for (const a of live) {
      for (const b of live) {
        if (a === b || a.cells.size >= b.cells.size || ![...a.cells].every((c) => b.cells.has(c))) continue
        for (const c of a.cells) b.cells.delete(c)
        b.n -= a.n
        grew = true
      }
    }
  }
  return { safe, cats }
}

/** Plays from one tap using only certain moves. True when that opens every safe cell. */
export function fair(s: State, first: number): boolean {
  const play: State = { ...s, open: s.open.map(() => false), flag: s.flag.map(() => false) }
  reveal(play, first)
  for (;;) {
    if (won(play)) return true
    const { safe } = deduce(play)
    if (!safe.size) return false
    for (const c of safe) reveal(play, c)
  }
}
export const won = (s: State): boolean => s.open.every((o, i) => o || s.cat[i])

export function start(size: number): State {
  const { cols, rows, cats } = SIZES[size]!
  const none = () => Array<boolean>(cols * rows).fill(false)
  return { cols, rows, cats, cat: none(), open: none(), flag: none(), laid: false }
}

/** Lays the cats after the first tap, again and again until the board can be finished without a guess. */
export function lay(s: State, first: number, rng: Rng): number {
  const near = new Set([first, ...ring(first, s.cols, s.rows)])
  const cells = s.cat.flatMap((_, i) => (near.has(i) ? [] : [i]))
  for (let tries = 1; ; tries++) {
    s.cat.fill(false)
    for (const i of rng.shuffle(cells).slice(0, s.cats)) s.cat[i] = true
    if (fair(s, first)) {
      s.laid = true
      return tries
    }
  }
}
