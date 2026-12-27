import { isRed, rankOf, suitOf } from '../../shared/cards.ts'
import type { Rng } from '../../engine/rng.ts'
import { solve } from './solve.ts'

export interface State {
  /** Face down; the last one is drawn next. */
  stock: number[]
  waste: number[]
  /** How many cards of each suit are home. */
  home: number[]
  cols: number[][]
  /** Face-down cards at the bottom of each column. */
  hidden: number[]
  moves: number
}
export const HOME = 52

export function deal(rng: Rng): State {
  const deck = rng.shuffle(Array.from({ length: 52 }, (_, i) => i))
  const cols = Array.from({ length: 7 }, (_, i) => deck.splice(0, i + 1))
  return { stock: deck, waste: [], home: [0, 0, 0, 0], cols, hidden: [0, 1, 2, 3, 4, 5, 6], moves: 0 }
}
/** Deals again until the solver has won one, so every game can be won. */
export function start(rng: Rng): State {
  for (;;) {
    const s = deal(rng)
    if (solve(s, 2500)) return s
  }
}

export const canHome = (s: Pick<State, 'home'>, card: number): boolean => s.home[suitOf(card)] === rankOf(card)
/** Down by one in the other colour; only a king starts an empty column. */
export function fits(col: number[], card: number): boolean {
  const top = col.at(-1)
  return top === undefined ? rankOf(card) === 12 : rankOf(top) === rankOf(card) + 1 && isRed(top) !== isRed(card)
}

export function draw(s: State): boolean {
  if (!s.stock.length && !s.waste.length) return false
  if (s.stock.length) s.waste.push(s.stock.pop()!)
  else s.stock = s.waste.splice(0).reverse()
  s.moves++
  return true
}

/** Where a card lies: 'waste', 'home' or its column. */
export function find(s: State, card: number): 'waste' | 'home' | number | null {
  if (s.waste.at(-1) === card) return 'waste'
  if (rankOf(card) === s.home[suitOf(card)]! - 1) return 'home'
  const col = s.cols.findIndex((c) => c.includes(card))
  return col >= 0 && s.cols[col]!.indexOf(card) >= s.hidden[col]! ? col : null
}

/** Moves a card, with everything that lies on it, to a column or home. False when the rules do not allow it. */
export function move(s: State, card: number, to: number | 'home'): boolean {
  const from = find(s, card)
  if (from === null || from === to) return false
  const run = typeof from === 'number' ? s.cols[from]!.slice(s.cols[from]!.indexOf(card)) : [card]
  if (to === 'home' ? run.length > 1 || !canHome(s, card) : !fits(s.cols[to]!, card)) return false
  if (from === 'waste') s.waste.pop()
  else if (from === 'home') s.home[suitOf(card)]!--
  else {
    s.cols[from]!.splice(-run.length)
    // The next card turns over.
    s.hidden[from] = Math.max(0, Math.min(s.hidden[from]!, s.cols[from]!.length - 1))
  }
  if (to === 'home') s.home[suitOf(card)]!++
  else s.cols[to]!.push(...run)
  s.moves++
  return true
}

/** What one tap does: home if possible, else the most useful column. */
export function best(s: State, card: number): number | 'home' | null {
  const from = find(s, card)
  if (from === null || from === 'home') return null
  const top = typeof from !== 'number' || s.cols[from]!.at(-1) === card
  if (top && canHome(s, card)) return 'home'
  const open = s.cols.flatMap((col, i) => (i !== from && fits(col, card) ? [i] : []))
  // Moving a king from the bottom of one column to another empty one changes nothing.
  if (typeof from === 'number' && rankOf(card) === 12 && s.cols[from]!.indexOf(card) === 0) return null
  return open.sort((a, b) => s.hidden[b]! - s.hidden[a]!)[0] ?? null
}

export const won = (s: State): boolean => s.home.reduce((a, b) => a + b, 0) === HOME
/** Everything lies open, so the rest is only clicking. */
export const open = (s: State): boolean => s.hidden.every((n) => !n)
