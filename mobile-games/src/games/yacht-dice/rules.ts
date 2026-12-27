import type { Rng } from '../../engine/rng.ts'

export const BOXES = ['ones', 'twos', 'threes', 'fours', 'fives', 'sixes', 'three', 'four', 'house', 'small', 'large', 'yacht', 'chance'] as const
export type Box = (typeof BOXES)[number]
export const BONUS = 35
export const BONUS_AT = 63

export interface Sheet {
  scores: Partial<Record<Box, number>>
}
export interface State {
  sheets: Sheet[]
  turn: number
  dice: number[]
  held: boolean[]
  /** Throws left in this turn. */
  left: number
}
export const start = (players: number): State => ({ sheets: Array.from({ length: players }, () => ({ scores: {} })), turn: 0, dice: [0, 0, 0, 0, 0], held: [false, false, false, false, false], left: 3 })

export function points(dice: readonly number[], box: Box): number {
  const count = [0, 0, 0, 0, 0, 0, 0]
  let sum = 0
  for (const d of dice) {
    count[d]!++
    sum += d
  }
  const most = Math.max(...count)
  const upper = BOXES.indexOf(box)
  if (upper < 6) return count[upper + 1]! * (upper + 1)
  let run = 0
  let longest = 0
  for (let i = 1; i <= 6; i++) longest = Math.max(longest, (run = count[i] ? run + 1 : 0))
  switch (box) {
    case 'three':
      return most >= 3 ? sum : 0
    case 'four':
      return most >= 4 ? sum : 0
    case 'house':
      return (count.includes(3) && count.includes(2)) || most === 5 ? 25 : 0
    case 'small':
      return longest >= 4 ? 30 : 0
    case 'large':
      return longest >= 5 ? 40 : 0
    case 'yacht':
      return most === 5 ? 50 : 0
    default:
      return sum
  }
}
export const upper = (s: Sheet): number => BOXES.slice(0, 6).reduce((sum, b) => sum + (s.scores[b] ?? 0), 0)
export const total = (s: Sheet): number => BOXES.reduce((sum, b) => sum + (s.scores[b] ?? 0), 0) + (upper(s) >= BONUS_AT ? BONUS : 0)
export const full = (s: Sheet): boolean => BOXES.every((b) => s.scores[b] !== undefined)

export function roll(s: State, rng: Rng): boolean {
  if (!s.left || s.held.every(Boolean)) return false
  s.dice = s.dice.map((d, i) => (s.held[i] && s.left < 3 ? d : 1 + rng.int(6)))
  s.left--
  return true
}
/** Writes the score and passes the dice on. */
export function write(s: State, box: Box): number | null {
  const sheet = s.sheets[s.turn]!
  if (s.left === 3 || sheet.scores[box] !== undefined) return null
  const got = points(s.dice, box)
  sheet.scores[box] = got
  s.turn = (s.turn + 1) % s.sheets.length
  s.left = 3
  s.held = [false, false, false, false, false]
  return got
}
export const over = (s: State): boolean => s.sheets.every(full)

/** What a box brings on average in good play. A throw is worth writing where it beats this by the most. */
const PAR: Record<Box, number> = { ones: 2.1, twos: 5.3, threes: 8.6, fours: 12.2, fives: 15.7, sixes: 19.2, three: 21.7, four: 13.1, house: 22.6, small: 29.5, large: 32.7, yacht: 16.9, chance: 22 }

/** All ways to throw n dice, sorted, with their chance. */
const THROWS: { dice: number[]; p: number }[][] = [[{ dice: [], p: 1 }]]
for (let n = 1; n <= 5; n++) {
  const seen = new Map<string, { dice: number[]; p: number }>()
  for (const { dice, p } of THROWS[n - 1]!) for (let d = 1; d <= 6; d++) {
    const next = [...dice, d].sort((a, b) => a - b)
    const key = next.join('')
    const old = seen.get(key)
    if (old) old.p += p / 6
    else seen.set(key, { dice: next, p: p / 6 })
  }
  THROWS.push([...seen.values()])
}

/** The best box for these dice, and how much better than usual it is. */
export function bestBox(sheet: Sheet, dice: readonly number[]): { box: Box; gain: number } {
  let best: { box: Box; gain: number } | null = null
  for (const box of BOXES) {
    if (sheet.scores[box] !== undefined) continue
    const i = BOXES.indexOf(box)
    const got = points(dice, box)
    // Three of a kind in the upper boxes is the pace for the bonus.
    const gain = got - PAR[box] + (i < 6 ? (got - 3 * (i + 1)) * 0.35 : 0)
    if (!best || gain > best.gain) best = { box, gain }
  }
  return best!
}

/** Which dice to keep, worked out exactly over all throws that can still come. */
export function plan(sheet: Sheet, dice: readonly number[], left: number): boolean[] {
  const worth = new Map<string, number>()
  const final = (d: readonly number[]): number => {
    const key = [...d].sort((a, b) => a - b).join('')
    let v = worth.get(key)
    if (v === undefined) worth.set(key, (v = bestBox(sheet, d).gain))
    return v
  }
  /** The mean value of keeping these dice and throwing the rest, with `more` throws after that one. */
  const memo = new Map<string, number>()
  const mean = (keep: number[], more: number): number => {
    const key = `${more}|${[...keep].sort((a, b) => a - b).join('')}`
    let v = memo.get(key)
    if (v !== undefined) return v
    v = 0
    for (const { dice: add, p } of THROWS[5 - keep.length]!) v += p * (more ? reach([...keep, ...add], more) : final([...keep, ...add]))
    memo.set(key, v)
    return v
  }
  const reached = new Map<string, number>()
  const reach = (d: number[], more: number): number => {
    const key = `${more}|${[...d].sort((a, b) => a - b).join('')}`
    let v = reached.get(key)
    if (v !== undefined) return v
    v = -Infinity
    for (let mask = 0; mask < 32; mask++) v = Math.max(v, mask === 31 ? final(d) : mean(d.filter((_, i) => mask & (1 << i)), more - 1))
    reached.set(key, v)
    return v
  }
  let best = { mask: 31, v: final(dice) }
  if (left) for (let mask = 0; mask < 31; mask++) {
    const v = mean(dice.filter((_, i) => mask & (1 << i)), left - 1)
    if (v > best.v + 1e-9) best = { mask, v }
  }
  return dice.map((_, i) => !!(best.mask & (1 << i)))
}
