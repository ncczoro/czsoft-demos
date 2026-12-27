import { HOLES, type Hole } from './holes.ts'

export const BALL = 6.5
export const CUP = 10.5
/** After this many the ball is picked up, so nobody is stuck on a hole. */
export const LIMIT = 8
const STEPS = 4
const SLOWEST = 70
const FASTEST = 640
const THICK = 4

export interface State {
  hole: number
  x: number
  y: number
  vx: number
  vy: number
  /** Where this stroke began: a ball in the water goes back here. */
  from: { x: number; y: number }
  strokes: number[]
  rolling: boolean
  /** Seconds the ball has hardly moved. */
  idle: number
  in: boolean
  /** Seconds on this hole; the mills turn by it. */
  time: number
}
export type Event = { kind: 'wall' | 'bump' | 'mill'; x: number; y: number; power: number } | { kind: 'splash' | 'cup' | 'rest' }

export const hole = (s: State): Hole => HOLES[s.hole]!
export function start(first = 0): State {
  const s = { hole: first, strokes: HOLES.map(() => 0) } as State
  place(s)
  return s
}
function place(s: State): void {
  const [x, y] = hole(s).tee
  Object.assign(s, { x, y, vx: 0, vy: 0, from: { x, y }, rolling: false, idle: 0, in: false, time: 0 })
}
export const speedOf = (power: number): number => SLOWEST + (FASTEST - SLOWEST) * Math.max(0, Math.min(1, power))

/** `angle` in radians, `power` from 0 to 1. */
export function shoot(s: State, angle: number, power: number): boolean {
  if (s.rolling || s.in || s.strokes[s.hole]! >= LIMIT) return false
  const v = speedOf(power)
  s.from = { x: s.x, y: s.y }
  s.vx = Math.cos(angle) * v
  s.vy = Math.sin(angle) * v
  s.strokes[s.hole]!++
  s.rolling = true
  s.idle = 0
  return true
}
/** The hole is done when the ball is in, or picked up. */
export const holed = (s: State): boolean => s.in || (!s.rolling && s.strokes[s.hole]! >= LIMIT)
export function next(s: State): boolean {
  if (s.hole >= HOLES.length - 1) return false
  s.hole++
  place(s)
  return true
}

const DRAG = 0.55
const GRASS = 70
/** How far a ball rolls on flat grass before it stops. */
export function reach(power: number): number {
  const v = speedOf(power)
  return v / DRAG - (GRASS / DRAG ** 2) * Math.log(1 + (DRAG * v) / GRASS)
}
/** The power that rolls this far. */
export function powerFor(distance: number): number {
  let lo = 0
  let hi = 1
  for (let i = 0; i < 24; i++) {
    const mid = (lo + hi) / 2
    if (reach(mid) < distance) lo = mid
    else hi = mid
  }
  return hi
}

export const millAngle = (mill: readonly [number, number, number, number], time: number): number => mill[3] * time * Math.PI * 2

const inside = (x: number, y: number, [bx, by, w, h]: readonly [number, number, number, number, ...number[]]): boolean => x > bx && x < bx + w && y > by && y < by + h
export const inPond = (x: number, y: number, [bx, by, w, h]: readonly [number, number, number, number]): boolean => ((x - bx - w / 2) / (w / 2)) ** 2 + ((y - by - h / 2) / (h / 2)) ** 2 < 1

export function step(s: State, dt: number): Event[] {
  const out: Event[] = []
  s.time += dt
  if (!s.rolling) return out
  const at = hole(s)
  const h = dt / STEPS
  for (let n = 0; n < STEPS; n++) {
    const time = s.time - dt + h * (n + 1)
    const v = Math.hypot(s.vx, s.vy)
    const sandy = at.sand?.some((b) => inside(s.x, s.y, b))
    const slow = v > 0 ? Math.max(0, 1 - ((sandy ? 420 + 3 * v : GRASS + DRAG * v) * h) / v) : 0
    s.vx *= slow
    s.vy *= slow
    for (const b of at.slopes ?? []) if (inside(s.x, s.y, b)) {
      s.vx += b[4] * h
      s.vy += b[5] * h
    }
    // A slow ball is drawn to the cup's edge.
    const cx = at.cup[0] - s.x
    const cy = at.cup[1] - s.y
    const d = Math.hypot(cx, cy)
    if (d < CUP + 4 && v < 190) {
      s.vx += (cx / (d || 1)) * 420 * h
      s.vy += (cy / (d || 1)) * 420 * h
    }
    s.x += s.vx * h
    s.y += s.vy * h
    if (d < CUP && v < 340) {
      Object.assign(s, { x: at.cup[0], y: at.cup[1], vx: 0, vy: 0, rolling: false, in: true })
      out.push({ kind: 'cup' })
      return out
    }
    hitLines(s, at.edge, out)
    for (const b of at.blocks ?? []) hitLines(s, b, out)
    for (const [bx, by, r] of at.bumpers ?? []) {
      const dx = s.x - bx
      const dy = s.y - by
      const far = Math.hypot(dx, dy) || 0.001
      if (far >= r + BALL) continue
      const nx = dx / far
      const ny = dy / far
      s.x = bx + nx * (r + BALL)
      s.y = by + ny * (r + BALL)
      const into = s.vx * nx + s.vy * ny
      if (into < 0) {
        const kick = Math.max(150, -into * 1.02)
        s.vx += (kick - into) * nx
        s.vy += (kick - into) * ny
        out.push({ kind: 'bump', x: bx, y: by, power: kick })
      }
    }
    for (const m of at.mills ?? []) {
      const a = millAngle(m, time)
      const ex = Math.cos(a) * m[2]
      const ey = Math.sin(a) * m[2]
      const turn = m[3] * Math.PI * 2
      hit(s, m[0] - ex, m[1] - ey, m[0] + ex, m[1] + ey, THICK, out, 'mill', (x, y) => [-(y - m[1]) * turn, (x - m[0]) * turn])
    }
    if (at.water?.some((b) => inPond(s.x, s.y, b))) {
      Object.assign(s, { x: s.from.x, y: s.from.y, vx: 0, vy: 0, rolling: false })
      s.strokes[s.hole] = Math.min(LIMIT, s.strokes[s.hole]! + 1)
      out.push({ kind: 'splash' })
      return out
    }
  }
  s.idle = Math.hypot(s.vx, s.vy) < 9 ? s.idle + dt : 0
  if (s.idle > 0.25) {
    s.vx = s.vy = 0
    s.rolling = false
    out.push({ kind: 'rest' })
  }
  return out
}

function hitLines(s: State, shape: readonly number[], out: Event[]): void {
  const n = shape.length
  for (let i = 0; i < n; i += 2) hit(s, shape[i]!, shape[i + 1]!, shape[(i + 2) % n]!, shape[(i + 3) % n]!, 0, out, 'wall')
}
/** Pushes the ball off one line and mirrors its speed, measured against the line's own movement. */
function hit(s: State, ax: number, ay: number, bx: number, by: number, thick: number, out: Event[], kind: 'wall' | 'mill', moves?: (x: number, y: number) => [number, number]): void {
  const ux = bx - ax
  const uy = by - ay
  const k = Math.max(0, Math.min(1, ((s.x - ax) * ux + (s.y - ay) * uy) / (ux * ux + uy * uy)))
  const px = ax + ux * k
  const py = ay + uy * k
  const dx = s.x - px
  const dy = s.y - py
  const d = Math.hypot(dx, dy) || 0.001
  const r = BALL + thick
  if (d >= r) return
  const nx = dx / d
  const ny = dy / d
  s.x = px + nx * r
  s.y = py + ny * r
  const [wx, wy] = moves?.(px, py) ?? [0, 0]
  const into = (s.vx - wx) * nx + (s.vy - wy) * ny
  if (into >= 0) return
  s.vx -= 1.8 * into * nx
  s.vy -= 1.8 * into * ny
  if (into < -25) out.push({ kind, x: px, y: py, power: -into })
}
