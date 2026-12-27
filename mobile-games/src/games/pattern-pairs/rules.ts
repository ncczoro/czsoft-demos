import type { Rng } from '../../engine/rng.ts'

/** Columns and rows for each size. */
export const SIZES = [
  { cols: 3, rows: 4 },
  { cols: 4, rows: 4 },
  { cols: 4, rows: 6 },
] as const

export interface State {
  cols: number
  rows: number
  /** The pattern under each card. */
  cards: number[]
  found: boolean[]
  /** Cards lying open now, at most two. */
  open: number[]
  turns: number
  /** Cards that have been open before. */
  seen: Set<number>
}
export function start(size: number, patterns: number, rng: Rng): State {
  const { cols, rows } = SIZES[size]!
  const kinds = rng.shuffle(Array.from({ length: patterns }, (_, i) => i)).slice(0, (cols * rows) / 2)
  return { cols, rows, cards: rng.shuffle([...kinds, ...kinds]), found: Array(cols * rows).fill(false), open: [], turns: 0, seen: new Set() }
}

/** Turns a card over. 'pair' when it matches the open one, 'miss' when it does not. */
export function flip(s: State, i: number): 'first' | 'pair' | 'miss' | null {
  if (s.found[i] !== false || s.open.includes(i) || s.open.length === 2) return null
  s.open.push(i)
  s.seen.add(i)
  if (s.open.length === 1) return 'first'
  s.turns++
  const [a, b] = s.open as [number, number]
  if (s.cards[a] !== s.cards[b]) return 'miss'
  s.found[a] = s.found[b] = true
  s.open = []
  return 'pair'
}
export const cover = (s: State): void => void (s.open = [])
export const won = (s: State): boolean => s.found.every(Boolean)
