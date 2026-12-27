import type { Rng } from '../../engine/rng.ts'

export const FLOOR_H = 34
export const FIRST = 170
const LEFT = 6
const RIGHT = 354

export interface Floor {
  x: number
  w: number
}
export interface State {
  floors: Floor[]
  /** The floor on the crane. */
  x: number
  w: number
  dir: 1 | -1
  score: number
  /** Perfect drops in a row. */
  streak: number
  over: boolean
}
export interface Drop {
  perfect: boolean
  /** The part that was cut off, if any. */
  cut: Floor | null
  grew: boolean
}

export const start = (): State => ({ floors: [{ x: 95, w: FIRST }], x: LEFT, w: FIRST, dir: 1, score: 0, streak: 0, over: false })
export const speed = (score: number): number => 150 + Math.min(score, 60) * 3.6

export function step(s: State, dt: number): void {
  s.x += s.dir * speed(s.score) * dt
  if (s.x + s.w > RIGHT) {
    s.x = 2 * (RIGHT - s.w) - s.x
    s.dir = -1
  }
  if (s.x < LEFT) {
    s.x = 2 * LEFT - s.x
    s.dir = 1
  }
}

/** Lets go of the floor. What hangs over is cut off; a near-perfect drop snaps, and every third in a row grows back. */
export function drop(s: State, rng: Rng): Drop | null {
  const below = s.floors.at(-1)!
  const off = s.x - below.x
  if (Math.abs(off) >= s.w) {
    s.over = true
    return null
  }
  const perfect = Math.abs(off) <= 5
  let cut: Floor | null = null
  let grew = false
  if (perfect) {
    s.x = below.x
    s.streak++
    if (s.streak % 3 === 0 && s.w < FIRST) {
      const more = Math.min(14, FIRST - s.w)
      s.x = Math.max(LEFT, Math.min(RIGHT - s.w - more, s.x - more / 2))
      s.w += more
      grew = true
    }
  } else {
    s.streak = 0
    const keep = s.w - Math.abs(off)
    cut = off > 0 ? { x: below.x + below.w, w: off } : { x: s.x, w: -off }
    s.x = Math.max(s.x, below.x)
    s.w = keep
  }
  s.floors.push({ x: s.x, w: s.w })
  s.score++
  // The next floor comes in from either side.
  s.dir = rng.chance(0.5) ? 1 : -1
  s.x = s.dir > 0 ? LEFT : RIGHT - s.w
  return { perfect, cut, grew }
}
