import type { Rules } from '../../shared/search.ts'

/** 24 points: three squares inside each other, eight points on each, starting top left and going round. */
export const POINTS = 24
/** Where a point is on a 7 × 7 grid. */
export const place = (i: number): { x: number; y: number } => {
  const ring = Math.floor(i / 8)
  const [x, y] = [[0, 0], [1, 0], [2, 0], [2, 1], [2, 2], [1, 2], [0, 2], [0, 1]][i % 8]!
  return { x: ring + x! * (3 - ring), y: ring + y! * (3 - ring) }
}
/** Points joined by a line. */
export const NEXT: number[][] = Array.from({ length: POINTS }, (_, i) => {
  const ring = Math.floor(i / 8)
  const at = i % 8
  const out = [ring * 8 + ((at + 1) % 8), ring * 8 + ((at + 7) % 8)]
  if (at % 2) for (const r of [ring - 1, ring + 1]) if (r >= 0 && r < 3) out.push(r * 8 + at)
  return out
})
/** The 16 rows of three. */
export const MILLS: number[][] = [
  ...[0, 8, 16].flatMap((r) => [0, 2, 4, 6].map((c) => [r + c, r + c + 1, r + ((c + 2) % 8)])),
  ...[1, 3, 5, 7].map((c) => [c, c + 8, c + 16]),
]
const THROUGH: number[][][] = Array.from({ length: POINTS }, (_, i) => MILLS.filter((m) => m.includes(i)))

export interface State {
  at: (0 | 1 | -1)[]
  /** Pieces still to be placed. */
  hand: [number, number]
  turn: 0 | 1
  /** A mill was closed: the same side now takes a piece. */
  take: boolean
  quiet: number
}
export type Move = { from: number; to: number } | { take: number }
export const start = (): State => ({ at: Array(POINTS).fill(-1), hand: [9, 9], turn: 0, take: false, quiet: 0 })

export const inMill = (s: State, i: number): boolean => s.at[i] !== -1 && THROUGH[i]!.some((m) => m.every((p) => s.at[p] === s.at[i]))
const count = (s: State, side: 0 | 1): number => s.at.reduce<number>((n, p) => (p === side ? n + 1 : n), 0)
export const flies = (s: State, side: 0 | 1): boolean => !s.hand[side] && count(s, side) === 3

export const rules: Rules<State, Move> = {
  turn: (s) => s.turn,
  moves(s) {
    const other = s.turn ? 0 : 1
    if (s.take) {
      const all = s.at.flatMap((p, i) => (p === other ? [i] : []))
      const open = all.filter((i) => !inMill(s, i))
      return (open.length ? open : all).map((take) => ({ take }))
    }
    const free = s.at.flatMap((p, i) => (p === -1 ? [i] : []))
    // Points that close a mill, or stop one, are looked at first.
    const heat = (to: number, from: number) => THROUGH[to]!.reduce((n, m) => {
      const own = m.filter((p) => p !== from && s.at[p] === s.turn).length
      const their = m.filter((p) => s.at[p] === other).length
      return n + (own === 2 ? 9 : own) + (their === 2 ? 6 : 0)
    }, 0)
    const moves = s.hand[s.turn]
      ? free.map((to) => ({ from: -1, to }))
      : s.at.flatMap((p, from) => (p !== s.turn ? [] : (flies(s, s.turn) ? free : NEXT[from]!.filter((to) => s.at[to] === -1)).map((to) => ({ from, to }))))
    return moves.map((m) => ({ m, h: heat(m.to, m.from) })).sort((a, b) => b.h - a.h).map(({ m }) => m)
  },
  play(s, move) {
    const next: State = { at: [...s.at], hand: [...s.hand], turn: s.turn ? 0 : 1, take: false, quiet: s.quiet + 1 }
    if ('take' in move) {
      next.at[move.take] = -1
      next.quiet = 0
      return next
    }
    if (move.from < 0) {
      next.hand[s.turn]--
      next.quiet = 0
    } else next.at[move.from] = -1
    next.at[move.to] = s.turn
    if (inMill(next, move.to) && next.at.includes(next.turn)) {
      next.take = true
      next.turn = s.turn
    }
    return next
  },
  winner(s) {
    for (const side of [0, 1] as const) if (s.hand[side] + count(s, side) < 3) return side ? 0 : 1
    if (!s.take && !s.hand[s.turn] && !flies(s, s.turn) && !s.at.some((p, i) => p === s.turn && NEXT[i]!.some((to) => s.at[to] === -1))) return s.turn ? 0 : 1
    return s.quiet >= 60 ? 2 : null
  },
  value(s) {
    let v = 0
    for (const m of MILLS) {
      const a = m.filter((p) => s.at[p] === 0).length
      const b = m.filter((p) => s.at[p] === 1).length
      if (!b) v += [0, 0, 3, 7][a]!
      if (!a) v -= [0, 0, 3, 7][b]!
    }
    for (let i = 0; i < POINTS; i++) if (s.at[i] !== -1) v += (s.at[i] ? -1 : 1) * (16 + NEXT[i]!.filter((n) => s.at[n] === -1).length)
    return v + (s.hand[0] - s.hand[1]) * 16 + (s.take ? (s.turn ? -14 : 14) : 0)
  },
}
