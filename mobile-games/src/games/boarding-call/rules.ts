import { around } from '../../engine/grid.ts'
import { Rng } from '../../engine/rng.ts'

export const SEATS = 3
export const BENCH = 5
export const WALL = -2
export const FREE = -1

export interface State {
  cols: number
  rows: number
  /** The colour in each cell, FREE or WALL. People leave by the top row. */
  hall: number[]
  /** Colours of the buses, in the order they arrive. */
  buses: number[]
  /** The bus at the stop, and how many sit in it. */
  bus: number
  aboard: number
  bench: number[]
}

export const copy = (s: State): State => ({ ...s, hall: [...s.hall], bench: [...s.bench] })
export const left = (s: State): number => s.hall.filter((c) => c >= 0).length + s.bench.length

/** The way out: cells from the person to the top row, or null when others stand in the way. */
export function way(s: State, from: number): number[] | null {
  const came = new Map([[from, -1]])
  for (const cell of came.keys()) {
    if (cell < s.cols) {
      const path: number[] = []
      for (let c = cell; c >= 0; c = came.get(c)!) path.unshift(c)
      return path
    }
    for (const next of around(cell, s.cols, s.rows)) if (s.hall[next] === FREE && !came.has(next)) came.set(next, cell)
  }
  return null
}

/** Full buses leave; people on the bench board the next one if it is theirs. */
function arrive(s: State): void {
  while (s.aboard === SEATS) {
    s.bus++
    s.aboard = 0
    for (let i = 0; i < s.bench.length && s.aboard < SEATS; ) {
      if (s.bench[i] !== s.buses[s.bus]) i++
      else {
        s.bench.splice(i, 1)
        s.aboard++
      }
    }
  }
}

/** Calls a person: onto the bus if the colour is right, else to the bench. False when neither has room. */
export function call(s: State, cell: number): 'bus' | 'bench' | null {
  const colour = s.hall[cell]!
  const mine = s.buses[s.bus] === colour
  if (colour < 0 || !way(s, cell) || (!mine && s.bench.length >= BENCH)) return null
  s.hall[cell] = FREE
  if (!mine) return s.bench.push(colour), 'bench'
  s.aboard++
  arrive(s)
  return 'bus'
}

export const options = (s: State): number[] => s.hall.flatMap((c, i) => (c >= 0 && way(s, i) ? [i] : []))
/** Nobody who can be called has a place to go. */
export const stuck = (s: State): boolean => left(s) > 0 && options(s).every((i) => s.hall[i] !== s.buses[s.bus]) && s.bench.length >= BENCH

/**
 * Depth-first search for calls that empty the hall; null when none is found within the budget.
 * Who has left decides everything else (buses, bench), so a set of positions already tried is enough.
 */
export function solve(s: State, budget = 6000): number[] | null {
  const seen = new Set<string>()
  const search = (at: State): number[] | null => {
    if (!left(at)) return []
    const key = at.hall.map((c) => (c >= 0 ? 1 : 0)).join('')
    if (seen.has(key) || budget-- <= 0) return null
    seen.add(key)
    const now = at.buses[at.bus]
    const soon = at.buses.slice(at.bus, at.bus + 3)
    const rank = (i: number) => (at.hall[i] === now ? 0 : 1 + (soon.indexOf(at.hall[i]!) + 4) % 4)
    for (const i of options(at).sort((a, b) => rank(a) - rank(b))) {
      const next = copy(at)
      if (!call(next, i)) continue
      const rest = search(next)
      if (rest) return [i, ...rest]
    }
    return null
  }
  return search(s)
}

export function make(level: number): State {
  const rng = new Rng(level * 211)
  const cols = Math.min(4 + Math.floor(level / 4), 7)
  const rows = Math.min(3 + Math.floor((level + 1) / 3), 7)
  const colours = Math.min(3 + Math.floor(level / 4), 7)
  const hall: number[] = Array.from({ length: cols * rows }, (_, i) => (i >= cols && level > 3 && rng.chance(0.1) ? WALL : 0))
  // A walled-in cell cannot be emptied: turn it into wall too, then trim to whole buses.
  const s: State = { cols, rows, hall, buses: [], bus: 0, aboard: 0, bench: [] }
  const open = { ...s, hall: hall.map((c) => (c === WALL ? WALL : FREE)) }
  hall.forEach((c, i) => c === 0 && !way(open, i) && (hall[i] = WALL))
  while (hall.filter((c) => c === 0).length % SEATS) hall[rng.pick([...hall.keys()].filter((i) => hall[i] === 0))] = FREE
  const people = hall.filter((c) => c === 0).length
  while (s.buses.length < people / SEATS) {
    const next = rng.int(colours)
    if (next !== s.buses.at(-1)) s.buses.push(next)
  }
  // Empty the hall in a random order that works, and give out colours along the way so the bench never overflows.
  // Playing the same order back is a solution, so every level can be won.
  const most = Math.min(2 + Math.floor(level / 5), BENCH - 1)
  const need = new Map<number, number>()
  for (const c of s.buses) need.set(c, (need.get(c) ?? 0) + SEATS)
  const play = copy(s)
  const result = [...hall]
  for (let n = 0; n < people; n++) {
    const cell = rng.pick(options(play))
    const now = play.buses[play.bus]!
    const later = play.buses.slice(play.bus + 1, play.bus + 4).filter((c) => c !== now && need.get(c)! > 0)
    const colour = later.length && play.bench.length < most && rng.chance(0.45) ? rng.pick(later) : now
    need.set(colour, need.get(colour)! - 1)
    result[cell] = play.hall[cell] = colour
    call(play, cell)
  }
  s.hall = result
  return s
}
