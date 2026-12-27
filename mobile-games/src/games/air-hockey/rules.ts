import type { Rng } from '../../engine/rng.ts'

/** The table, in stage units. Side 0 plays at the bottom, side 1 at the top. */
export const L = 14
export const R = 346
export const T = 14
export const B = 626
export const MID = (T + B) / 2
export const GOAL = 82
export const PUCK = 17
export const MALLET = 27
export const TO_WIN = 5
const FASTEST = 880
const STEPS = 5

export interface Body {
  x: number
  y: number
  vx: number
  vy: number
}
export interface Mallet extends Body {
  /** Where the hand wants to be. */
  tx: number
  ty: number
}
export interface State {
  puck: Body
  mallets: [Mallet, Mallet]
  score: [number, number]
  /** Seconds until the puck is in play. */
  wait: number
  /** Seconds the puck has been in one half. */
  camped: number
  half: 0 | 1
}
export type Event = { kind: 'wall' | 'hit'; x: number; y: number; power: number } | { kind: 'goal'; side: 0 | 1 } | { kind: 'reset' }

const home = (side: 0 | 1): Mallet => ({ x: 180, y: side ? T + 90 : B - 90, vx: 0, vy: 0, tx: 180, ty: side ? T + 90 : B - 90 })
/** The side that was scored on gets the puck. */
function serve(s: State, side: 0 | 1): void {
  s.puck = { x: 180, y: MID + (side ? -60 : 60), vx: 0, vy: 0 }
  s.wait = 0.8
  s.camped = 0
  s.half = side
}
export function start(): State {
  const s: State = { puck: { x: 180, y: MID, vx: 0, vy: 0 }, mallets: [home(0), home(1)], score: [0, 0], wait: 0, camped: 0, half: 0 }
  serve(s, 0)
  return s
}

const clamp = (v: number, a: number, b: number) => (v < a ? a : v > b ? b : v)
/** A mallet stays on its own half. */
export function aim(s: State, side: 0 | 1, x: number, y: number): void {
  const m = s.mallets[side]
  m.tx = clamp(x, L + MALLET, R - MALLET)
  m.ty = side ? clamp(y, T + MALLET, MID - MALLET) : clamp(y, MID + MALLET, B - MALLET)
}

export function step(s: State, dt: number, reach: readonly [number, number] = [1400, 1400]): Event[] {
  const out: Event[] = []
  const h = dt / STEPS
  const { puck } = s
  s.wait = Math.max(0, s.wait - dt)
  for (let n = 0; n < STEPS; n++) {
    for (const side of [0, 1] as const) {
      const m = s.mallets[side]
      const dx = m.tx - m.x
      const dy = m.ty - m.y
      const d = Math.hypot(dx, dy)
      const go = Math.min(d, reach[side] * h)
      const x = d ? m.x + (dx / d) * go : m.x
      const y = d ? m.y + (dy / d) * go : m.y
      m.vx = (x - m.x) / h
      m.vy = (y - m.y) / h
      m.x = x
      m.y = y
    }
    const slow = 1 - 0.22 * h
    puck.vx *= slow
    puck.vy *= slow
    if (!s.wait) {
      puck.x += puck.vx * h
      puck.y += puck.vy * h
    }
    for (const m of s.mallets) {
      const dx = puck.x - m.x
      const dy = puck.y - m.y
      const d = Math.hypot(dx, dy) || 0.001
      const over = PUCK + MALLET - d
      if (over <= 0) continue
      const nx = dx / d
      const ny = dy / d
      puck.x += nx * over
      puck.y += ny * over
      const into = (puck.vx - m.vx) * nx + (puck.vy - m.vy) * ny
      if (into < 0) {
        // The mallet is held by a hand, so it does not give way.
        puck.vx -= 1.85 * into * nx
        puck.vy -= 1.85 * into * ny
        s.wait = 0
        out.push({ kind: 'hit', x: puck.x - nx * PUCK, y: puck.y - ny * PUCK, power: -into })
      }
    }
    const fast = Math.hypot(puck.vx, puck.vy)
    if (fast > FASTEST) {
      puck.vx *= FASTEST / fast
      puck.vy *= FASTEST / fast
    }
    const wall = (power: number) => out.push({ kind: 'wall', x: puck.x, y: puck.y, power: Math.abs(power) })
    if (puck.x < L + PUCK) {
      if (puck.vx < -20) wall(puck.vx)
      puck.x = L + PUCK
      puck.vx = Math.abs(puck.vx) * 0.93
    } else if (puck.x > R - PUCK) {
      if (puck.vx > 20) wall(puck.vx)
      puck.x = R - PUCK
      puck.vx = -Math.abs(puck.vx) * 0.93
    }
    const inGoal = Math.abs(puck.x - 180) < GOAL - PUCK * 0.55
    if (!inGoal) {
      if (puck.y < T + PUCK) {
        if (puck.vy < -20) wall(puck.vy)
        puck.y = T + PUCK
        puck.vy = Math.abs(puck.vy) * 0.93
      } else if (puck.y > B - PUCK) {
        if (puck.vy > 20) wall(puck.vy)
        puck.y = B - PUCK
        puck.vy = -Math.abs(puck.vy) * 0.93
      }
    } else if (puck.y < T - PUCK || puck.y > B + PUCK) {
      const side = puck.y < T ? 0 : 1
      s.score[side]++
      out.push({ kind: 'goal', side })
      serve(s, side ? 0 : 1)
      return out
    }
    // Pressed against the edge, the puck stays and the mallet gives way.
    for (const m of s.mallets) {
      const dx = m.x - puck.x
      const dy = m.y - puck.y
      const d = Math.hypot(dx, dy) || 0.001
      const over = PUCK + MALLET - d
      if (over > 0.01) {
        m.x += (dx / d) * over
        m.y += (dy / d) * over
      }
    }
  }
  const half = puck.y > MID ? 0 : 1
  s.camped = half === s.half ? s.camped + dt : 0
  s.half = half
  // Nobody may keep the puck: after seven seconds it goes to the other side.
  if (s.camped > 7) {
    serve(s, half ? 0 : 1)
    out.push({ kind: 'reset' })
  }
  return out
}
export const winner = (s: State): 0 | 1 | null => (s.score[0] >= TO_WIN ? 0 : s.score[1] >= TO_WIN ? 1 : null)

export interface Skill {
  /** Units a second. */
  speed: number
  /** How far its guess is off, in units, for a fast puck. */
  off: number
  /** Seconds between two looks at the puck. */
  look: number
}
export const EASY: Skill = { speed: 300, off: 66, look: 0.32 }
export const HARD: Skill = { speed: 520, off: 40, look: 0.15 }

export interface Mind {
  next: number
  x: number
  y: number
  /** The way it wants to send the puck, once it has decided. */
  shot: { x: number; y: number } | null
  /** Behind the puck and on its way through it. */
  go: boolean
}
export const mind = (side: 0 | 1): Mind => ({ next: 0, x: 180, y: side ? T + 90 : B - 90, shot: null, go: false })

/** The computer: covers its goal, and when the puck is slow on its half it gets behind it and shoots, straight or off a side wall. */
export function think(s: State, side: 0 | 1, skill: Skill, m: Mind, dt: number, rng: Rng): void {
  const { puck } = s
  const me = s.mallets[side]
  const up = side ? 1 : -1
  const base = side ? T : B
  /** Distances from its own goal line, so both sides think alike. */
  const depth = (puck.y - base) * up
  const away = puck.vy * up
  const fast = Math.hypot(puck.vx, puck.vy)
  m.next -= dt
  if (depth < MID - T + 6 && fast < 250) {
    if (!m.shot) {
      const wall = rng.pick([0, 0, L + PUCK, R - PUCK])
      const goal = 180 + rng.range(-40, 40)
      const x = (wall ? 2 * wall - goal : goal) - puck.x
      const y = (base + (B - T) * up - puck.y) * 1
      const turn = (rng.range(-1, 1) * skill.off) / 500
      const d = Math.hypot(x, y)
      m.shot = { x: (x * Math.cos(turn) - y * Math.sin(turn)) / d, y: (x * Math.sin(turn) + y * Math.cos(turn)) / d }
      m.go = false
    }
    const back = { x: puck.x - m.shot.x * 66, y: puck.y - m.shot.y * 66 }
    const mine = (me.y - base) * up
    if (!m.go && (Math.hypot(back.x - me.x, back.y - me.y) < 14 || (depth < 70 && mine < depth - 8))) m.go = true
    if (m.go) aim(s, side, puck.x + m.shot.x * 24, puck.y + m.shot.y * 24)
    // In front of the puck: around it first, or it would push it into its own goal.
    else if (mine > depth - 20) aim(s, side, puck.x + (me.x < puck.x ? -58 : 58), base + Math.max(MALLET, depth - 50) * up)
    else aim(s, side, back.x, back.y)
    return
  }
  m.shot = null
  if (m.next <= 0) {
    m.next = skill.look * rng.range(0.7, 1.4)
    const line = 74
    const off = rng.range(-1, 1) * skill.off * Math.min(1.3, fast / 480)
    if (away < -40) {
      // Where will it cross the line? The side walls mirror its way.
      const t = Math.max(0, Math.min(1.5, (depth - line) / -away))
      const span = R - L - 2 * PUCK
      let p = (puck.x + puck.vx * t - L - PUCK) % (2 * span)
      if (p < 0) p += 2 * span
      m.x = Math.max(110, Math.min(250, L + PUCK + (p > span ? 2 * span - p : p) + off))
    } else m.x = 180 + (puck.x - 180) * 0.35
    m.y = base + line * up
  }
  aim(s, side, m.x, m.y)
}
