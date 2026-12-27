import type { Rules } from '../../shared/search.ts'

/** Brandubh, the small Irish form of the Norse king's table: a king and four guards against eight attackers. */
export const SIZE = 7
const CELLS = SIZE * SIZE
export const THRONE = 24
export const CORNERS = [0, 6, 42, 48]
const DIRS = [1, -1, SIZE, -SIZE]

/** 0 empty, 1 attacker, 2 guard, 3 king. */
export type Piece = 0 | 1 | 2 | 3
export interface State {
  at: Piece[]
  /** Side 0 holds the king; the attackers, side 1, move first. */
  turn: 0 | 1
  king: number
  /** The king has been caught. */
  caught: boolean
  quiet: number
}
export interface Move {
  from: number
  to: number
}
export function start(): State {
  const at = Array<Piece>(CELLS).fill(0)
  at[THRONE] = 3
  for (const d of DIRS) {
    at[THRONE + d] = 2
    at[THRONE + d * 2] = 1
    at[THRONE + d * 3] = 1
  }
  return { at, turn: 1, king: THRONE, caught: false, quiet: 0 }
}

export const sideOf = (piece: Piece): 0 | 1 | -1 => (piece === 0 ? -1 : piece === 1 ? 1 : 0)
/** The square one step on, or -1 past the edge. */
const next = (cell: number, d: number): number => {
  const to = cell + d
  if (to < 0 || to >= CELLS || (Math.abs(d) === 1 && Math.floor(to / SIZE) !== Math.floor(cell / SIZE))) return -1
  return to
}
const special = (cell: number): boolean => cell === THRONE || CORNERS.includes(cell)

/** Pieces move like a rook. Only the king may stop on the throne or in a corner; anyone may pass the empty throne. */
export function reach(s: State, from: number): number[] {
  const out: number[] = []
  for (const d of DIRS) for (let to = next(from, d); to >= 0 && !s.at[to]; to = next(to, d)) if (s.at[from] === 3 || !special(to)) out.push(to)
  return out
}

/** Would this square help the given side to catch a piece next to it? */
const hostile = (at: Piece[], cell: number, side: 0 | 1): boolean => cell >= 0 && (sideOf(at[cell]!) === side || CORNERS.includes(cell) || (cell === THRONE && !at[cell]))

export function captures(at: Piece[], to: number, side: 0 | 1): number[] {
  return DIRS.flatMap((d) => {
    const cell = next(to, d)
    if (cell < 0 || !at[cell] || sideOf(at[cell]) === side) return []
    if (at[cell] === 3) {
      // Near his throne the king has to be surrounded; elsewhere two are enough.
      const near = cell === THRONE || DIRS.some((x) => next(cell, x) === THRONE)
      const caught = near ? DIRS.every((x) => hostile(at, next(cell, x), 1)) : hostile(at, next(cell, d), 1)
      return caught ? [cell] : []
    }
    return hostile(at, next(cell, d), side) ? [cell] : []
  })
}

export const rules: Rules<State, Move> = {
  turn: (s) => s.turn,
  moves(s) {
    const out: Move[] = []
    // The king first: his moves decide most games.
    if (!s.turn) for (const to of reach(s, s.king)) out.push({ from: s.king, to })
    for (let from = 0; from < CELLS; from++) if (sideOf(s.at[from]!) === s.turn && from !== s.king) for (const to of reach(s, from)) out.push({ from, to })
    return out
  },
  play(s, { from, to }) {
    const at = [...s.at]
    at[to] = at[from]!
    at[from] = 0
    const gone = captures(at, to, s.turn)
    let caught = false
    for (const cell of gone) {
      if (at[cell] === 3) caught = true
      at[cell] = 0
    }
    return { at, turn: s.turn ? 0 : 1, king: from === s.king ? to : s.king, caught, quiet: gone.length ? 0 : s.quiet + 1 }
  },
  winner(s) {
    if (s.caught) return 1
    if (CORNERS.includes(s.king)) return 0
    if (s.quiet >= 60) return 2
    return s.at.some((p, cell) => sideOf(p) === s.turn && DIRS.some((d) => {
      const to = next(cell, d)
      return to >= 0 && !s.at[to] && (p === 3 || !special(to) || reach(s, cell).length > 0)
    })) ? null : s.turn ? 0 : 1
  },
  value(s) {
    let v = 0
    for (const p of s.at) v += p === 2 ? 16 : p === 1 ? -10 : 0
    // How many moves the king is away from a corner.
    const first = reach(s, s.king)
    const ways = first.filter((c) => CORNERS.includes(c)).length
    if (ways) v += ways > 1 || !s.turn ? 220 : 55
    else if (first.some((c) => reach({ ...s, at: s.at.map((p, i) => (i === s.king ? 0 : i === c ? 3 : p)) }, c).some((x) => CORNERS.includes(x)))) v += 22
    v += first.length
    // Attackers beside the king press him.
    for (const d of DIRS) if (s.at[next(s.king, d)] === 1) v -= 7
    return v
  },
}
