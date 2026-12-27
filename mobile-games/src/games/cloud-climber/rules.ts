import type { Rng } from '../../engine/rng.ts'

export const JUMP = 620
export const GRAVITY = 1100
const SPRING = 1010
/** The fastest sideways move, which decides which clouds can be reached. */
export const DRIFT = 340
/** No step up is ever higher than this; a jump rises about 175. */
export const STEP_UP = 128

export type Kind = 'cloud' | 'drift' | 'thin' | 'spring'
export interface Cloud {
  x: number
  /** Height above the start; up is more. */
  y: number
  w: number
  kind: Kind
  /** For the drifting ones: where they are on their way. */
  phase: number
  home: number
  gone: boolean
  star: boolean
}
export interface State {
  x: number
  y: number
  vx: number
  vy: number
  top: number
  stars: number
  time: number
  clouds: Cloud[]
  /** The highest cloud of the main way up. */
  last: number
  over: boolean
}
export type Event = 'jump' | 'spring' | 'thin' | 'star' | 'over'

export const score = (s: State): number => Math.floor(s.top / 10) + s.stars * 10

/** Adds clouds until the way is laid well above the screen. */
export function grow(s: State, rng: Rng): void {
  while (s.last < s.top + 760) {
    const hard = Math.min(1, s.last / 9000)
    const y = s.last + rng.range(58, 78 + hard * (STEP_UP - 78))
    const w = 74 - hard * 26
    const kind: Kind = rng.chance(0.07) ? 'spring' : rng.chance(0.08 + hard * 0.4) ? 'drift' : 'cloud'
    const x = rng.range(w / 2, 360 - w / 2)
    s.clouds.push({ x, y, w, kind, phase: rng.range(0, 6), home: x, gone: false, star: rng.chance(0.2) })
    // Thin ones hold only once. They are never the only way.
    if (rng.chance(0.1 + hard * 0.3)) s.clouds.push({ x: rng.range(30, 330), y: y - rng.range(18, 40), w: 60, kind: 'thin', phase: 0, home: 0, gone: false, star: false })
    s.last = y
  }
}

export function start(rng: Rng): State {
  const s: State = { x: 180, y: 6, vx: 0, vy: JUMP, top: 0, stars: 0, time: 0, clouds: [{ x: 180, y: 0, w: 360, kind: 'cloud', phase: 0, home: 180, gone: false, star: false }], last: 0, over: false }
  grow(s, rng)
  return s
}

/** `push` is the way to go: -1 to 1. */
export function step(s: State, dt: number, push: number, rng: Rng): Event[] {
  if (s.over) return []
  const out: Event[] = []
  s.time += dt
  s.vx += (push * DRIFT - s.vx) * Math.min(1, dt * 12)
  // Leaving on one side means coming in on the other.
  s.x = (s.x + s.vx * dt + 360) % 360
  const was = s.y
  s.vy -= GRAVITY * dt
  s.y += s.vy * dt
  for (const c of s.clouds) {
    if (c.kind === 'drift') c.x = 180 + Math.sin(s.time * 0.9 + c.phase) * (180 - c.w / 2)
    if (c.gone) continue
    const side = Math.min(Math.abs(c.x - s.x), 360 - Math.abs(c.x - s.x))
    if (c.star && side < 26 && Math.abs(c.y + 30 - s.y - 14) < 30) {
      c.star = false
      s.stars++
      out.push('star')
    }
    // Only falling feet land, and only when they pass the top of the cloud in this step.
    if (s.vy >= 0 || was < c.y || s.y > c.y || side > c.w / 2 + 9) continue
    s.y = c.y
    s.vy = c.kind === 'spring' ? SPRING : JUMP
    if (c.kind === 'thin') c.gone = true
    out.push(c.kind === 'spring' ? 'spring' : c.kind === 'thin' ? 'thin' : 'jump')
    break
  }
  s.top = Math.max(s.top, s.y)
  s.clouds = s.clouds.filter((c) => c.y > s.top - 420)
  grow(s, rng)
  if (s.y < s.top - 400) {
    s.over = true
    out.push('over')
  }
  return out
}
