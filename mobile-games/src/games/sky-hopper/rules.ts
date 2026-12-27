import type { Rng } from '../../engine/rng.ts'

export const KITE_X = 104
export const KITE_R = 13
export const GROUND = 586
export const POLE = 54
const GRAVITY = 1180
const LIFT = -372
const APART = 212

export interface Gate {
  x: number
  /** The middle of the opening and its height. */
  y: number
  gap: number
  passed: boolean
}
export interface State {
  y: number
  vy: number
  gates: Gate[]
  score: number
  time: number
  flying: boolean
  over: boolean
}

export const speed = (score: number): number => 128 + Math.min(score, 50) * 1.3
const gap = (score: number) => 176 - Math.min(score, 40) * 1.15

/**
 * The next opening is never further up or down than the kite can climb or fall on the way there,
 * with a third of the time to spare.
 */
export function nextGate(last: Gate | undefined, score: number, rng: Rng): Gate {
  const x = last ? last.x + APART : 430
  const from = last?.y ?? 300
  const time = (APART - POLE) / speed(score)
  const far = Math.min(170, time * 0.66 * 230)
  const g = gap(score)
  const y = Math.max(96 + g / 2 - 40, Math.min(GROUND - 50 - g / 2, from + rng.range(-far, far)))
  return { x, y, gap: g, passed: false }
}

export function start(rng: Rng): State {
  const s: State = { y: 300, vy: 0, gates: [], score: 0, time: 0, flying: false, over: false }
  for (let i = 0; i < 3; i++) s.gates.push(nextGate(s.gates.at(-1), 0, rng))
  return s
}

export function lift(s: State): void {
  s.flying = true
  s.vy = LIFT
}

export const hits = (s: State, g: Gate): boolean => {
  // Circle against the two poles.
  const near = Math.max(g.x - POLE / 2, Math.min(KITE_X, g.x + POLE / 2)) - KITE_X
  const top = g.y - g.gap / 2
  const low = g.y + g.gap / 2
  const dy = Math.min(Math.abs(s.y - top), Math.abs(s.y - low))
  if (Math.abs(near) >= KITE_R) return false
  return s.y < top || s.y > low || Math.hypot(near, dy) < KITE_R
}

/** One step. Returns true when a gate is passed. */
export function step(s: State, dt: number, rng: Rng): boolean {
  s.time += dt
  if (!s.flying) return false
  s.vy += GRAVITY * dt
  s.y = Math.max(16, s.y + s.vy * dt)
  let passed = false
  for (const g of s.gates) {
    g.x -= speed(s.score) * dt
    if (!g.passed && g.x + POLE / 2 < KITE_X - KITE_R) {
      g.passed = passed = true
      s.score++
    }
  }
  if (s.gates[0]!.x < -POLE) {
    s.gates.shift()
    s.gates.push(nextGate(s.gates.at(-1), s.score, rng))
  }
  if (s.y > GROUND - KITE_R || s.gates.some((g) => hits(s, g))) s.over = true
  return passed
}
