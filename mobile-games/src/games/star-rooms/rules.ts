import { around } from '../../engine/grid.ts'
import { Rng } from '../../engine/rng.ts'

export interface Puzzle {
  n: number
  /** The room each cell belongs to. */
  room: number[]
  /** The star's column in each row. */
  answer: number[]
}
export const EMPTY = 0
export const DOT = 1
export const STAR = 2

/** Up to `most` ways to place one star in each row, column and room with none touching, as columns by row. */
export function solve({ n, room }: { n: number; room: readonly number[] }, most = 2): number[][] {
  const found: number[][] = []
  const at: number[] = []
  const place = (y: number, cols: number, rooms: number): void => {
    if (y === n) return void found.push([...at])
    for (let x = 0; x < n; x++) {
      const r = room[y * n + x]!
      if (cols & (1 << x) || rooms & (1 << r) || (y && Math.abs(at[y - 1]! - x) < 2)) continue
      at[y] = x
      place(y + 1, cols | (1 << x), rooms | (1 << r))
      if (found.length >= most) return
    }
  }
  place(0, 0, 0)
  return found
}

/** Is every room still in one piece without this cell? */
function whole(n: number, room: readonly number[], without: number): boolean {
  const r = room[without]!
  const cells = room.flatMap((v, i) => (v === r && i !== without ? [i] : []))
  if (!cells.length) return false
  const seen = new Set([cells[0]!])
  for (const c of seen) for (const next of around(c, n, n)) if (room[next] === r && next !== without) seen.add(next)
  return seen.size === cells.length
}

/**
 * Places the stars first, grows a room around each, then moves walls until no other answer is left:
 * every other answer uses some cell that the real one does not, and giving that cell to a neighbouring room breaks it.
 */
export function make(level: number): Puzzle {
  const n = Math.min(5 + Math.floor((level + 1) / 3), 9)
  for (let seed = level * 1000; ; seed++) {
    const rng = new Rng(seed)
    const cols = rng.shuffle(Array.from({ length: n }, (_, i) => i))
    if (cols.some((x, y) => y > 0 && Math.abs(x - cols[y - 1]!) < 2)) continue
    const room = Array<number>(n * n).fill(-1)
    cols.forEach((x, y) => (room[y * n + x] = y))
    for (;;) {
      const edge = room.flatMap((r, i) => (r < 0 && around(i, n, n).some((c) => room[c]! >= 0) ? [i] : []))
      if (!edge.length) break
      const cell = rng.pick(edge)
      room[cell] = room[rng.pick(around(cell, n, n).filter((c) => room[c]! >= 0))]!
    }
    for (let tries = 0; tries < 80; tries++) {
      const other = solve({ n, room }, 2).find((a) => a.some((x, y) => x !== cols[y]))
      if (!other) return { n, room, answer: cols }
      const moves = other.flatMap((x, y) => {
        const cell = y * n + x
        if (x === cols[y] || !whole(n, room, cell)) return []
        return around(cell, n, n).flatMap((c) => (room[c] !== room[cell] ? [[cell, room[c]!] as const] : []))
      })
      if (!moves.length) break
      const [cell, to] = rng.pick(moves)
      room[cell] = to
    }
  }
}

/** Stars that share a row, a column or a room, or touch. */
export function clashes({ n, room }: Puzzle, marks: readonly number[]): Set<number> {
  const stars = marks.flatMap((m, i) => (m === STAR ? [i] : []))
  const bad = new Set<number>()
  for (const a of stars) {
    for (const b of stars) {
      if (a === b) continue
      const dx = Math.abs((a % n) - (b % n))
      const dy = Math.abs(Math.floor(a / n) - Math.floor(b / n))
      if (!dx || !dy || room[a] === room[b] || (dx < 2 && dy < 2)) bad.add(a)
    }
  }
  return bad
}
export const done = (p: Puzzle, marks: readonly number[]): boolean => marks.filter((m) => m === STAR).length === p.n && !clashes(p, marks).size
