import type { Rng } from '../../engine/rng.ts'

/** The basket's inside, in stage units. */
export const LEFT = 24
export const RIGHT = 336
export const FLOOR = 604
/** Fruit resting above this line ends the game. */
export const LINE = 168
export const RADII = [13, 18, 24, 30, 37, 45, 54, 64, 75, 88]
export const LAST = RADII.length - 1

export interface Fruit {
  id: number
  kind: number
  x: number
  y: number
  /** Where it was one step ago: the difference is its speed (Verlet integration). */
  px: number
  py: number
  turn: number
  /** Steps since it was dropped or made. */
  age: number
}
export interface State {
  fruit: Fruit[]
  score: number
  now: number
  next: number
  /** Steps that fruit has rested above the line. */
  danger: number
  over: boolean
  ids: number
}

const GRAVITY = 1500
const STEPS = 2
const ROUNDS = 7

/** Only the five smallest are ever dropped, the small ones more often. */
export const pick = (rng: Rng): number => Math.min(rng.int(5), rng.int(5))

export const start = (rng: Rng): State => ({ fruit: [], score: 0, now: pick(rng), next: pick(rng), danger: 0, over: false, ids: 0 })

export function add(s: State, kind: number, x: number, y: number): Fruit {
  const r = RADII[kind]!
  const at = Math.max(LEFT + r, Math.min(RIGHT - r, x))
  const fruit: Fruit = { id: s.ids++, kind, x: at, y, px: at, py: y, turn: 0, age: 0 }
  s.fruit.push(fruit)
  return fruit
}

/** Drops the fruit in hand and moves the next one up. */
export function drop(s: State, x: number, rng: Rng): Fruit {
  // A hair off centre, so a stack of equal fruit never balances on one point.
  const fruit = add(s, s.now, x + (rng.next() - 0.5) * 0.6, LINE - 60)
  s.now = s.next
  s.next = pick(rng)
  return fruit
}

/** One step of 1/60 s. Returns the fruit made by merging. */
export function step(s: State, dt = 1 / 60): Fruit[] {
  const made: Fruit[] = []
  const h = dt / STEPS
  for (let n = 0; n < STEPS; n++) {
    for (const f of s.fruit) {
      const vx = (f.x - f.px) * 0.996
      const vy = (f.y - f.py) * 0.996
      f.px = f.x
      f.py = f.y
      f.x += vx
      f.y += vy + GRAVITY * h * h
    }
    const pairs = new Set<Fruit>()
    const fresh: Fruit[] = []
    for (let round = 0; round < ROUNDS; round++) {
      for (let i = 0; i < s.fruit.length; i++) {
        const a = s.fruit[i]!
        const ra = RADII[a.kind]!
        for (let j = i + 1; j < s.fruit.length; j++) {
          const b = s.fruit[j]!
          const reach = ra + RADII[b.kind]!
          const dx = b.x - a.x
          const dy = b.y - a.y
          const d2 = dx * dx + dy * dy
          if (d2 >= reach * reach) continue
          if (a.kind === b.kind && a.kind < LAST && !pairs.has(a) && !pairs.has(b)) {
            pairs.add(a).add(b)
            fresh.push(merge(s, a, b))
            continue
          }
          const d = Math.sqrt(d2) || 0.001
          const push = (reach - d) / d
          // The heavier one gives way less.
          const share = RADII[b.kind]! ** 2 / (ra ** 2 + RADII[b.kind]! ** 2)
          a.x -= dx * push * share
          a.y -= dy * push * share
          b.x += dx * push * (1 - share)
          b.y += dy * push * (1 - share)
          // Friction: skins that rub share a little of their sideways speed.
          const slip = ((b.x - b.px - (a.x - a.px)) * -dy + (b.y - b.py - (a.y - a.py)) * dx) / d2
          a.px -= -dy * slip * 0.02
          a.py -= dx * slip * 0.02
          b.px += -dy * slip * 0.02
          b.py += dx * slip * 0.02
        }
        if (a.x < LEFT + ra) a.x = LEFT + ra
        if (a.x > RIGHT - ra) a.x = RIGHT - ra
        if (a.y > FLOOR - ra) {
          a.y = FLOOR - ra
          a.px += (a.x - a.px) * 0.06
        }
      }
      if (pairs.size) s.fruit = s.fruit.filter((f) => !pairs.has(f))
    }
    s.fruit.push(...fresh)
    made.push(...fresh)
    for (const f of s.fruit) f.turn += (f.x - f.px) / RADII[f.kind]!
  }
  let high = false
  for (const f of s.fruit) {
    f.age++
    if (f.age > 50 && f.y - RADII[f.kind]! < LINE) high = true
  }
  s.danger = high ? s.danger + 1 : 0
  if (s.danger > 100) s.over = true
  return made
}

function merge(s: State, a: Fruit, b: Fruit): Fruit {
  const kind = a.kind + 1
  s.score += ((kind + 1) * (kind + 2)) / 2
  const x = (a.x + b.x) / 2
  const y = (a.y + b.y) / 2
  return { id: s.ids++, kind, x, y, px: x - (a.x - a.px + b.x - b.px) / 4, py: y - (a.y - a.py + b.y - b.py) / 4, turn: 0, age: 0 }
}
