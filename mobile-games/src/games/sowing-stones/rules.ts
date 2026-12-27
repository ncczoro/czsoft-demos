import type { Rules } from '../../shared/search.ts'

/** Oware, as played in tournaments (the Abapa rules). Houses 0–5 belong to side 0, 6–11 to side 1; sowing goes up the numbers. */
export interface State {
  houses: number[]
  store: [number, number]
  turn: 0 | 1
  /** Moves since the last capture. */
  quiet: number
}
export const start = (): State => ({ houses: Array(12).fill(4), store: [0, 0], turn: 0, quiet: 0 })

const mine = (house: number, side: number): boolean => Math.floor(house / 6) === side
const seeds = (houses: number[], side: number): number => houses.reduce((sum, n, i) => (mine(i, side) ? sum + n : sum), 0)

/** What a move does: where each seed lands, and which houses are taken. */
export function sow(s: State, house: number): { houses: number[]; path: number[]; taken: number[] } {
  const houses = [...s.houses]
  const path: number[] = []
  let hand = houses[house]!
  houses[house] = 0
  for (let at = house; hand > 0; ) {
    at = (at + 1) % 12
    // Twelve seeds or more go all the way round; the house they came from stays empty.
    if (at === house) continue
    houses[at]!++
    path.push(at)
    hand--
  }
  const taken: number[] = []
  for (let at = path.at(-1)!; !mine(at, s.turn) && (houses[at] === 2 || houses[at] === 3); at = (at + 11) % 12) taken.push(at)
  // Taking every seed the other side has is not allowed: the move counts, but nothing is taken.
  const all = taken.reduce((sum, i) => sum + houses[i]!, 0) === seeds(houses, 1 - s.turn)
  return { houses, path, taken: all ? [] : taken }
}

export const rules: Rules<State, number> = {
  turn: (s) => s.turn,
  moves(s) {
    const own = [0, 1, 2, 3, 4, 5].map((i) => i + s.turn * 6).filter((i) => s.houses[i])
    // A side with nothing left must be given seeds if that can be done.
    return seeds(s.houses, 1 - s.turn) ? own : own.filter((i) => sow(s, i).path.some((at) => !mine(at, s.turn)))
  },
  play(s, house) {
    const { houses, taken } = sow(s, house)
    const store: [number, number] = [...s.store]
    for (const i of taken) {
      store[s.turn] += houses[i]!
      houses[i] = 0
    }
    const next: State = { houses, store, turn: s.turn ? 0 : 1, quiet: taken.length ? 0 : s.quiet + 1 }
    // Nobody can move, or nothing happens any more: each side keeps what is in front of it.
    if (!rules.moves(next).length || next.quiet >= 40) {
      for (const side of [0, 1] as const) store[side] += seeds(houses, side)
      houses.fill(0)
    }
    return next
  },
  winner(s) {
    if (s.store[0] > 24) return 0
    if (s.store[1] > 24) return 1
    return s.store[0] + s.store[1] === 48 ? 2 : null
  },
  value(s) {
    // Houses with one or two seeds can be taken.
    const weak = (side: number) => s.houses.reduce((n, v, i) => (mine(i, side) && (v === 1 || v === 2) ? n + 1 : n), 0)
    return (s.store[0] - s.store[1]) * 10 + (weak(1) - weak(0)) * 2 + s.houses.slice(0, 6).filter(Boolean).length - s.houses.slice(6).filter(Boolean).length
  },
}
