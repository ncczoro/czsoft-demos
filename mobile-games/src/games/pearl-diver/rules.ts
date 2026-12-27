import type { Rng } from '../../engine/rng.ts'

export const SURFACE = 120
/** The sea floor, in stage units from the top. */
export const FLOOR = 1660
export const DIVES = 3
/** Seconds of air in a full tank. */
export const AIR = 30
/** Seconds of air won from bubbles and lost to a sting. */
export const VENT = 7
export const STING = 4

export interface Shell {
  x: number
  y: number
  worth: number
}
export interface Jelly {
  x: number
  y: number
  /** The middle of its way to and fro. */
  home: number
  swing: number
  pace: number
  phase: number
}
export interface State {
  x: number
  y: number
  vx: number
  vy: number
  air: number
  /** Pearls in the bag, not safe yet. */
  bag: number[]
  banked: number
  dive: number
  shells: Shell[]
  jellies: Jelly[]
  /** Streams of bubbles that fill the tank a little, once per dive. */
  vents: { x: number; y: number; used: boolean }[]
  /** Seconds in which nothing stings, right after a sting. */
  safe: number
  time: number
  /** Went down far enough for coming up to count. */
  under: boolean
  over: boolean
}
export type Event = { kind: 'pearl'; worth: number; x: number; y: number } | { kind: 'sting' | 'air' | 'low' | 'end' } | { kind: 'bank'; sum: number } | { kind: 'faint' }

/** What a pearl is worth grows with depth. */
export const worthAt = (y: number): number => (y < 480 ? 10 : y < 860 ? 20 : y < 1250 ? 40 : 70)
export const depth = (y: number): number => Math.max(0, Math.round((y - SURFACE) / 20))
/** A full bag is slow: that is the whole game. */
export const pace = (s: State): number => 168 - Math.min(8, s.bag.length) * 12

export function start(rng: Rng): State {
  const shells: Shell[] = []
  for (let y = 250; y < FLOOR - 20; y += 40) shells.push({ x: rng.range(28, 332), y: y + rng.range(-10, 10), worth: worthAt(y) })
  const jellies: Jelly[] = []
  for (let y = 380; y < FLOOR - 60; y += rng.range(105, 150) - y / 45) jellies.push({ x: 0, y, home: rng.range(110, 250), swing: rng.range(50, 105), pace: rng.range(0.5, 0.9) + y / 3600, phase: rng.range(0, 6) })
  const vents = [640, 1060, 1440].map((y) => ({ x: rng.range(50, 310), y, used: false }))
  return { x: 180, y: SURFACE, vx: 0, vy: 0, air: AIR, bag: [], banked: 0, dive: 1, shells, jellies, vents, safe: 0, time: 0, under: false, over: false }
}

/** One step; `dx`, `dy` is the direction of the swim, at most 1 long. */
export function step(s: State, dt: number, dx: number, dy: number): Event[] {
  if (s.over) return []
  const out: Event[] = []
  s.time += dt
  s.safe = Math.max(0, s.safe - dt)
  const speed = pace(s)
  // Water: it takes a moment to get going and to stop.
  const ease = Math.min(1, dt * 4.5)
  s.vx += (dx * speed - s.vx) * ease
  s.vy += (dy * speed - s.vy) * ease
  s.x = Math.max(16, Math.min(344, s.x + s.vx * dt))
  s.y = Math.max(SURFACE, Math.min(FLOOR - 14, s.y + s.vy * dt))
  for (const j of s.jellies) j.x = j.home + Math.sin(s.time * j.pace + j.phase) * j.swing

  if (s.y > SURFACE + 60) s.under = true
  if (s.y <= SURFACE + 1) {
    s.air = Math.min(AIR, s.air + dt * 30)
    if (s.under) {
      s.under = false
      const sum = s.bag.reduce((a, b) => a + b, 0)
      s.banked += sum
      s.bag = []
      out.push({ kind: 'bank', sum })
      again(s, out)
    }
    return out
  }
  const before = s.air
  s.air -= dt
  if (before > 12 && s.air <= 12) out.push({ kind: 'low' })
  if (s.air <= 0) {
    // Out of air: the bag is lost, the diver is pulled up.
    s.bag = []
    Object.assign(s, { x: 180, y: SURFACE, vx: 0, vy: 0, under: false, air: AIR })
    out.push({ kind: 'faint' })
    again(s, out)
    return out
  }
  s.shells = s.shells.filter((shell) => {
    if (Math.hypot(shell.x - s.x, shell.y - s.y) > 24) return true
    s.bag.push(shell.worth)
    out.push({ kind: 'pearl', worth: shell.worth, x: shell.x, y: shell.y })
    return false
  })
  for (const v of s.vents) {
    if (v.used || Math.abs(v.x - s.x) > 26 || Math.abs(v.y - s.y) > 44) continue
    v.used = true
    s.air = Math.min(AIR, s.air + VENT)
    out.push({ kind: 'air' })
  }
  if (!s.safe && s.jellies.some((j) => Math.hypot(j.x - s.x, j.y - s.y) < 27)) {
    s.safe = 1.6
    s.air = Math.max(0.5, s.air - STING)
    out.push({ kind: 'sting' })
  }
  return out
}

function again(s: State, out: Event[]): void {
  s.dive++
  for (const v of s.vents) v.used = false
  // Nothing left to find ends the day early.
  if (s.dive <= DIVES && s.shells.length) return
  s.over = true
  out.push({ kind: 'end' })
}
