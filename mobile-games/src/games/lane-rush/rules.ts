import type { Rng } from '../../engine/rng.ts'

export const LANES = 3
/** The rider's place on the road, and how far ahead rows appear. */
export const RIDER_Y = 500
const AHEAD = 760
/** Seconds a lane change takes. */
export const SWITCH = 0.16

export type Thing = 'car' | 'van' | 'cone' | 'coin' | null
export interface Row {
  /** Distance along the road. */
  at: number
  things: Thing[]
  /** A lane that is always open; the way from one row's to the next is always rideable. */
  open: number
}
export interface State {
  far: number
  lane: number
  /** Where the rider is between lanes, easing towards `lane`. */
  x: number
  rows: Row[]
  coins: number
  over: boolean
}

export const speed = (far: number): number => 250 + Math.min(far / 90, 260)
export const score = (s: State): number => Math.floor(s.far / 50) + s.coins * 5

export function nextRow(last: Row, rng: Rng): Row {
  // Room to change one lane at this speed and still react.
  const at = last.at + speed(last.at) * rng.range(0.52, 0.8) + 40
  const open = Math.max(0, Math.min(LANES - 1, last.open + rng.int(3) - 1))
  const things = Array.from({ length: LANES }, (_, lane): Thing => {
    if (lane === open) return rng.chance(0.62) ? 'coin' : null
    // The lane just left stays free too, so a late change does not end in a crash.
    if (lane === last.open && open !== last.open && rng.chance(0.55)) return null
    return rng.chance(0.68) ? rng.pick(['car', 'van', 'cone', 'car'] as const) : null
  })
  return { at, things, open }
}

export function start(rng: Rng): State {
  const s: State = { far: 0, lane: 1, x: 1, rows: [{ at: 520, things: [null, 'coin', null], open: 1 }], coins: 0, over: false }
  while (s.rows.at(-1)!.at < AHEAD) s.rows.push(nextRow(s.rows.at(-1)!, rng))
  return s
}
export const steer = (s: State, by: number): void => void (s.lane = Math.max(0, Math.min(LANES - 1, s.lane + by)))

/** Half the length on the road, which decides when things touch. */
const LONG: Record<Exclude<Thing, null>, number> = { car: 38, van: 46, cone: 14, coin: 14 }

export function step(s: State, dt: number, rng: Rng): 'coin' | 'crash' | null {
  s.far += speed(s.far) * dt
  const move = dt / SWITCH
  s.x += Math.max(-move, Math.min(move, s.lane - s.x))
  while (s.rows.at(-1)!.at < s.far + AHEAD) s.rows.push(nextRow(s.rows.at(-1)!, rng))
  while (s.rows[0]!.at < s.far - 220) s.rows.shift()
  let got: 'coin' | null = null
  for (const row of s.rows) {
    for (let lane = 0; lane < LANES; lane++) {
      const thing = row.things[lane]
      if (!thing || Math.abs(row.at - s.far) > LONG[thing] + 20 || Math.abs(lane - s.x) > 0.58) continue
      if (thing !== 'coin') {
        s.over = true
        return 'crash'
      }
      row.things[lane] = null
      s.coins++
      got = 'coin'
    }
  }
  return got
}
