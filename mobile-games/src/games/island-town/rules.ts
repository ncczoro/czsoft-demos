import type { Rng } from '../../engine/rng.ts'

export const SIZE = 6
const CELLS = SIZE * SIZE
export const HAND = 3
/** Buildings in one game. */
export const DECK = 20

export type Land = 'sea' | 'grass' | 'trees' | 'rock'
export const BUILDINGS = ['house', 'farm', 'market', 'mill', 'harbour', 'park'] as const
export type Building = (typeof BUILDINGS)[number]
type Near = Building | Land

/** Points for each neighbour, in all eight directions. The first number is for the building itself. */
export const LIKES: Record<Building, { own: number; near: Partial<Record<Near, number>> }> = {
  house: { own: 1, near: { house: 1, park: 2, market: 2, mill: -2 } },
  farm: { own: 1, near: { farm: 2, mill: 3, house: -1 } },
  market: { own: 2, near: { house: 2, harbour: 3, market: -3 } },
  mill: { own: 2, near: { farm: 2, trees: 1, house: -1 } },
  harbour: { own: 0, near: { sea: 1, market: 3, harbour: -3 } },
  park: { own: 1, near: { house: 2, trees: 2, rock: 1, mill: -2 } },
}

export interface State {
  land: Land[]
  built: (Building | null)[]
  hand: Building[]
  deck: Building[]
  score: number
  /** Reached by a simple helper that always takes the best square, times 0.9. */
  target: number
}

const at = (s: Pick<State, 'land' | 'built'>, cell: number): Near => s.built[cell] ?? s.land[cell]!
export const canBuild = (s: Pick<State, 'land' | 'built'>, cell: number): boolean => cell >= 0 && s.land[cell] !== 'sea' && !s.built[cell]

/** The squares next to one, in all eight directions. */
function beside(cell: number): number[] {
  const x = cell % SIZE
  const y = Math.floor(cell / SIZE)
  return [-1, 0, 1].flatMap((dy) =>
    [-1, 0, 1].flatMap((dx) => ((dx || dy) && x + dx >= 0 && x + dx < SIZE && y + dy >= 0 && y + dy < SIZE ? [cell + dy * SIZE + dx] : [])),
  )
}

export function worth(s: Pick<State, 'land' | 'built'>, kind: Building, cell: number): number {
  const { own, near } = LIKES[kind]
  return beside(cell).reduce((sum, n) => sum + (near[at(s, n)] ?? 0), own)
}

function island(rng: Rng): Land[] {
  for (;;) {
    const land = Array<Land>(CELLS).fill('sea')
    // Grows from the middle, so it is always one piece.
    const coast = [14]
    let left = 27
    while (left && coast.length) {
      const cell = coast.splice(rng.int(coast.length), 1)[0]!
      if (land[cell] !== 'sea') continue
      land[cell] = rng.chance(0.2) ? 'trees' : rng.chance(0.12) ? 'rock' : 'grass'
      left--
      for (const n of [cell - SIZE, cell + SIZE, cell % SIZE ? cell - 1 : -1, cell % SIZE < SIZE - 1 ? cell + 1 : -1]) if (n >= 0 && n < CELLS && land[n] === 'sea') coast.push(n)
    }
    if (land.filter((l) => l === 'trees').length >= 3) return land
  }
}

/** The best building and square right now, looking only at this turn. */
export function best(s: State): { i: number; cell: number; points: number } {
  let found = { i: 0, cell: -1, points: -Infinity }
  s.hand.forEach((kind, i) => {
    for (let cell = 0; cell < CELLS; cell++) {
      if (!canBuild(s, cell)) continue
      const points = worth(s, kind, cell)
      if (points > found.points) found = { i, cell, points }
    }
  })
  return found
}

export function build(s: State, i: number, cell: number): number | null {
  const kind = s.hand[i]
  if (!kind || !canBuild(s, cell)) return null
  const points = worth(s, kind, cell)
  s.score += points
  s.built[cell] = kind
  s.hand.splice(i, 1)
  const next = s.deck.shift()
  if (next) s.hand.splice(i, 0, next)
  return points
}
export const done = (s: State): boolean => !s.hand.length || !s.land.some((_, cell) => canBuild(s, cell))

export function start(rng: Rng): State {
  const land = island(rng)
  // At least two of each, the rest by chance, houses more often.
  const deck = rng.shuffle([...BUILDINGS, ...BUILDINGS, ...Array.from({ length: DECK - 12 }, () => rng.pick(['house', 'house', 'house', 'farm', 'farm', 'market', 'mill', 'park'] as const))])
  const s: State = { land, built: Array(CELLS).fill(null), hand: deck.splice(0, HAND), deck, score: 0, target: 0 }
  const helper: State = { ...s, built: [...s.built], hand: [...s.hand], deck: [...s.deck] }
  while (!done(helper)) {
    const { i, cell } = best(helper)
    build(helper, i, cell)
  }
  s.target = Math.floor(helper.score * 0.9)
  return s
}
