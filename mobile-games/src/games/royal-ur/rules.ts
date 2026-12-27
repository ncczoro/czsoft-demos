import type { Rng } from '../../engine/rng.ts'

/** The Royal Game of Ur, about 4,500 years old, by the rules read from a Babylonian tablet of 177 BC (the simple form). */
export const PIECES = 7
/** Squares on a side's way. 0 is waiting, 15 is home. */
export const HOME = 15
/** Landing on a rosette gives another throw. The one in the middle also keeps the piece safe. */
export const ROSETTES = [4, 8, 14]
export const SAFE = 8

export interface State {
  /** How far each piece has come. */
  at: [number[], number[]]
  turn: 0 | 1
  /** Null until the dice are thrown. */
  roll: number | null
}
export const start = (): State => ({ at: [Array(PIECES).fill(0), Array(PIECES).fill(0)], turn: 0, roll: null })

/** Squares 5 to 12 run down the middle and belong to both. */
export const shared = (square: number): boolean => square >= 5 && square <= 12

/** Four dice with two marked corners out of four: like tossing four coins. */
export const throwDice = (rng: Rng): number[] => Array.from({ length: 4 }, () => rng.int(2))
export const CHANCE = [1 / 16, 4 / 16, 6 / 16, 4 / 16, 1 / 16]

/** Pieces that can use this throw. Waiting pieces are all the same, so only one of them is listed. */
export function moves(s: State, roll = s.roll): number[] {
  if (!roll) return []
  const own = s.at[s.turn]
  const other = s.at[s.turn ? 0 : 1]
  let waiting = false
  return own.flatMap((from, i) => {
    const to = from + roll
    if (to > HOME || (to < HOME && own.includes(to)) || (to === SAFE && other.includes(SAFE))) return []
    if (from === 0) {
      if (waiting) return []
      waiting = true
    }
    return [i]
  })
}

/** Moves a piece by the throw; the turn passes on unless it lands on a rosette. */
export function play(s: State, piece: number): State {
  const roll = s.roll!
  const at: State['at'] = [[...s.at[0]], [...s.at[1]]]
  const to = at[s.turn][piece]! + roll
  at[s.turn][piece] = to
  if (shared(to)) {
    const other = at[s.turn ? 0 : 1]
    const hit = other.indexOf(to)
    if (hit >= 0) other[hit] = 0
  }
  return { at, turn: ROSETTES.includes(to) ? s.turn : s.turn ? 0 : 1, roll: null }
}
export const pass = (s: State): State => ({ ...s, turn: s.turn ? 0 : 1, roll: null })
export const winner = (s: State): 0 | 1 | null => (s.at[0].every((p) => p === HOME) ? 0 : s.at[1].every((p) => p === HOME) ? 1 : null)

/** Good for side 0 is positive. */
export function value(s: State): number {
  const w = winner(s)
  if (w !== null) return w ? -1000 : 1000
  const side = (n: 0 | 1) => {
    const other = s.at[n ? 0 : 1]
    return s.at[n].reduce((sum, p) => {
      let v = p + (p === HOME ? 5 : 0) + (p === SAFE ? 5 : 0)
      // The chance to be hit there by one throw.
      if (shared(p) && p !== SAFE) for (const o of other) if (p - o > 0 && p - o <= 4 && o < p) v -= CHANCE[p - o]! * p * 0.8
      return sum + v
    }, 0)
  }
  return side(0) - side(1)
}

/** The mean over all throws of the best that can follow. */
function expect(s: State, depth: number): number {
  if (!depth || winner(s) !== null) return value(s)
  let sum = 0
  for (let roll = 0; roll <= 4; roll++) {
    const list = moves({ ...s, roll }, roll)
    const best = list.length
      ? list.map((m) => expect(play({ ...s, roll }, m), depth - 1)).reduce((a, b) => (s.turn ? Math.min(a, b) : Math.max(a, b)))
      : expect(pass(s), depth - 1)
    sum += best * CHANCE[roll]!
  }
  return sum
}
export function choose(s: State, depth: number, rng: Rng): number {
  const sign = s.turn ? -1 : 1
  return rng
    .shuffle(moves(s))
    .map((m) => ({ m, v: sign * expect(play(s, m), depth) }))
    .reduce((a, b) => (b.v > a.v ? b : a)).m
}
