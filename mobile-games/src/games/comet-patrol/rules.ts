import type { Rng } from '../../engine/rng.ts'

/** Radius of a comet by size: a hit splits it into two of the next size down. */
export const RADIUS = [0, 13, 21, 31]
const POINTS = [0, 30, 20, 10]
export const SHIP_R = 11

export interface Rock {
  x: number
  y: number
  vx: number
  vy: number
  size: number
  hp: number
  /** Decides its shape and how it turns. */
  seed: number
  turn: number
}
export interface Saucer {
  x: number
  y: number
  vx: number
  hp: number
  fire: number
}
export interface Boss {
  x: number
  y: number
  vx: number
  hp: number
  max: number
  fire: number
  round: number
}
export type Gift = 'twin' | 'shield' | 'life'
export interface State {
  x: number
  y: number
  lives: number
  /** Streams of shots, 1 to 3. */
  power: number
  shield: boolean
  /** Seconds in which nothing hurts, right after a hit. */
  safe: number
  rocks: Rock[]
  saucers: Saucer[]
  boss: Boss | null
  shots: { x: number; y: number; vx: number }[]
  bolts: { x: number; y: number; vx: number; vy: number }[]
  gifts: { x: number; y: number; kind: Gift }[]
  wave: number
  /** Still to come in this wave. */
  due: ('rock' | 'saucer' | 'boss')[]
  pause: number
  fire: number
  score: number
  time: number
}
export type Event = { kind: 'shot' | 'split' | 'broken' | 'hurt' | 'shield' | 'wave' | 'boss' | 'bossdown' | 'over'; x: number; y: number } | { kind: 'gift'; gift: Gift; x: number; y: number }

export const start = (): State => ({
  x: 180,
  y: 520,
  lives: 3,
  power: 1,
  shield: false,
  safe: 0,
  rocks: [],
  saucers: [],
  boss: null,
  shots: [],
  bolts: [],
  gifts: [],
  wave: 0,
  due: [],
  pause: 1,
  fire: 0,
  score: 0,
  time: 0,
})

/** Every fourth wave ends with a big one. */
export const wave = (n: number): State['due'] => [
  ...Array.from({ length: 4 + Math.min(n, 9) }, (_, i) => (i % 4 === 3 && n > 1 ? 'saucer' : 'rock') as 'rock' | 'saucer'),
  ...(n % 4 === 0 ? (['boss'] as const) : []),
]

export function steer(s: State, x: number, y: number): void {
  s.x = Math.max(16, Math.min(344, x))
  s.y = Math.max(300, Math.min(600, y))
}

export function step(s: State, dt: number, rng: Rng): Event[] {
  if (s.lives <= 0) return []
  const out: Event[] = []
  s.time += dt
  s.safe = Math.max(0, s.safe - dt)
  const fall = 62 + Math.min(s.wave, 14) * 7

  // The next one comes when the sky has room for it.
  s.pause -= dt
  const busy = s.rocks.reduce((sum, r) => sum + r.size, 0) + s.saucers.length * 2
  if (!s.due.length && !busy && !s.boss && s.pause <= 0) {
    s.wave++
    s.due = wave(s.wave)
    s.pause = 1.6
    out.push({ kind: 'wave', x: 180, y: 240 })
  } else if (s.due.length && s.pause <= 0 && busy < 7 + s.wave && !(s.due[0] === 'boss' && busy)) {
    const next = s.due.shift()!
    s.pause = Math.max(0.5, 1.5 - s.wave * 0.07)
    if (next === 'rock') {
      const size = 1 + rng.int(3)
      s.rocks.push({ x: rng.range(30, 330), y: -36, vx: rng.range(-34, 34), vy: fall * rng.range(0.85, 1.15), size, hp: size, seed: rng.int(999), turn: rng.range(-1.4, 1.4) })
    } else if (next === 'saucer') s.saucers.push({ x: rng.chance(0.5) ? -20 : 380, y: rng.range(60, 180), vx: 0, hp: 3, fire: rng.range(0.8, 1.6) })
    else {
      const hp = 34 + s.wave * 9
      s.boss = { x: 180, y: -60, vx: 60, hp, max: hp, fire: 1.4, round: 0 }
      out.push({ kind: 'boss', x: 180, y: 90 })
    }
  }

  s.fire -= dt
  if (s.fire <= 0) {
    s.fire = 0.17
    for (let i = 0; i < s.power; i++) s.shots.push({ x: s.x + (i - (s.power - 1) / 2) * 13, y: s.y - 16, vx: (i - (s.power - 1) / 2) * 34 })
    out.push({ kind: 'shot', x: s.x, y: s.y })
  }
  for (const shot of s.shots) {
    shot.x += shot.vx * dt
    shot.y -= 560 * dt
  }
  for (const r of s.rocks) {
    r.x += r.vx * dt
    r.y += r.vy * dt
    if ((r.x < RADIUS[r.size]! && r.vx < 0) || (r.x > 360 - RADIUS[r.size]! && r.vx > 0)) r.vx = -r.vx
  }
  for (const u of s.saucers) {
    // They keep to the middle and lean towards the ship.
    u.vx += Math.sign(s.x - u.x) * 70 * dt
    u.vx = Math.max(-90, Math.min(90, u.vx))
    u.x += u.vx * dt
    u.y += 9 * dt
    u.fire -= dt
    if (u.fire > 0) continue
    u.fire = 2.1
    const gap = Math.hypot(s.x - u.x, s.y - u.y) || 1
    s.bolts.push({ x: u.x, y: u.y + 10, vx: ((s.x - u.x) / gap) * 165, vy: ((s.y - u.y) / gap) * 165 })
  }
  if (s.boss) {
    const b = s.boss
    b.y = Math.min(100, b.y + 70 * dt)
    b.x += b.vx * dt
    if ((b.x < 70 && b.vx < 0) || (b.x > 290 && b.vx > 0)) b.vx = -b.vx
    b.fire -= dt
    if (b.fire <= 0 && b.y >= 100) {
      b.fire = 1.35
      b.round++
      // A fan with a gap, then the gap moves: there is always a place to stand.
      for (let i = -3; i <= 3; i++) if (i !== (b.round % 5) - 2) s.bolts.push({ x: b.x, y: b.y + 40, vx: Math.sin(i * 0.3) * 175, vy: Math.cos(i * 0.3) * 175 })
    }
  }
  for (const b of s.bolts) {
    b.x += b.vx * dt
    b.y += b.vy * dt
  }

  for (const shot of s.shots) {
    const rock = s.rocks.find((r) => r.hp > 0 && Math.hypot(r.x - shot.x, r.y - shot.y) < RADIUS[r.size]! + 4)
    if (rock) {
      shot.y = -99
      if (--rock.hp > 0) continue
      s.score += POINTS[rock.size]!
      out.push({ kind: rock.size > 1 ? 'split' : 'broken', x: rock.x, y: rock.y })
      if (rock.size > 1) for (const side of [-1, 1]) s.rocks.push({ ...rock, x: rock.x + side * 8, vx: rock.vx * 0.5 + side * rng.range(30, 66), vy: rock.vy * rng.range(0.95, 1.2), size: rock.size - 1, hp: rock.size - 1, seed: rng.int(999), turn: -rock.turn * side })
      else if (rng.chance(0.09)) s.gifts.push({ x: rock.x, y: rock.y, kind: rng.pick(s.power < 3 ? (['twin', 'shield'] as const) : (['shield', 'shield', 'life'] as const)) })
      continue
    }
    const saucer = s.saucers.find((u) => u.hp > 0 && Math.abs(u.x - shot.x) < 24 && Math.abs(u.y - shot.y) < 13)
    if (saucer) {
      shot.y = -99
      if (--saucer.hp > 0) continue
      s.score += 50
      out.push({ kind: 'broken', x: saucer.x, y: saucer.y })
      if (rng.chance(0.35)) s.gifts.push({ x: saucer.x, y: saucer.y, kind: s.power < 3 ? 'twin' : 'shield' })
      continue
    }
    if (s.boss && Math.hypot(s.boss.x - shot.x, s.boss.y - shot.y) < 46) {
      shot.y = -99
      if (--s.boss.hp > 0) continue
      s.score += 500
      out.push({ kind: 'bossdown', x: s.boss.x, y: s.boss.y })
      s.gifts.push({ x: s.boss.x, y: s.boss.y, kind: 'life' })
      s.boss = null
      s.bolts = []
      s.pause = 2
    }
  }
  s.shots = s.shots.filter((shot) => shot.y > -20)
  s.rocks = s.rocks.filter((r) => r.hp > 0 && r.y < 690)
  s.saucers = s.saucers.filter((u) => u.hp > 0 && u.y < 330)
  s.bolts = s.bolts.filter((b) => b.y < 660 && b.x > -20 && b.x < 380)

  for (const gift of s.gifts) {
    gift.y += 95 * dt
    if (Math.hypot(gift.x - s.x, gift.y - s.y) > 32) continue
    if (gift.kind === 'twin') s.power = Math.min(3, s.power + 1)
    if (gift.kind === 'shield') s.shield = true
    if (gift.kind === 'life') s.lives = Math.min(5, s.lives + 1)
    s.score += 20
    out.push({ kind: 'gift', gift: gift.kind, x: gift.x, y: gift.y })
    gift.y = 999
  }
  s.gifts = s.gifts.filter((g) => g.y < 660)

  if (!s.safe) {
    const rock = s.rocks.find((r) => Math.hypot(r.x - s.x, r.y - s.y) < RADIUS[r.size]! + SHIP_R - 3)
    const bolt = s.bolts.find((b) => Math.hypot(b.x - s.x, b.y - s.y) < SHIP_R + 3)
    if (rock || bolt) {
      if (rock) rock.hp = 0
      if (bolt) bolt.y = 999
      s.safe = 1.6
      if (s.shield) {
        s.shield = false
        out.push({ kind: 'shield', x: s.x, y: s.y })
      } else {
        s.lives--
        s.power = Math.max(1, s.power - 1)
        out.push({ kind: s.lives > 0 ? 'hurt' : 'over', x: s.x, y: s.y })
      }
    }
  }
  return out
}
