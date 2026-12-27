import type { Rng } from '../../engine/rng.ts'

export const COLS = 7
export const ROWS = 10
export const WAVES = 10
/** The way through each map: the column it starts in, then every step. */
const MAPS = [
  { from: 1, way: 'DRRRRDDLLLLDDRRRRDDLLLLDD' },
  { from: 5, way: 'DDLLLLDDDRRURRDDDLLLDD' },
  { from: 0, way: 'DDDDDDRRUUUUURRDDDDDDDRRUUUUU' },
]

export type Light = 'candle' | 'beam' | 'frost'
/** Range is in squares, `rest` in seconds between flashes. */
export const LIGHTS: Record<Light, { cost: number; range: number; power: number; rest: number }> = {
  candle: { cost: 40, range: 1.75, power: 2, rest: 0.42 },
  beam: { cost: 80, range: 3.1, power: 11, rest: 1.7 },
  frost: { cost: 60, range: 1.75, power: 1, rest: 0.9 },
}
export const TOP = 3

export type Kind = 'shade' | 'runner' | 'brute' | 'giant'
const KINDS: Record<Kind, { hp: number; speed: number; coins: number; cost: number }> = {
  shade: { hp: 9, speed: 1, coins: 5, cost: 1 },
  runner: { hp: 6, speed: 1.8, coins: 5, cost: 1 },
  brute: { hp: 40, speed: 0.62, coins: 14, cost: 3 },
  giant: { hp: 260, speed: 0.45, coins: 60, cost: 8 },
}
export interface Lamp {
  kind: Light
  level: number
  wait: number
  /** Seconds the flash still shows, and where it went. */
  flash: number
  aim: { x: number; y: number }
}
export interface Foe {
  kind: Kind
  /** Squares walked along the way. */
  far: number
  hp: number
  max: number
  slow: number
}
export interface State {
  level: number
  path: number[]
  lamps: Map<number, Lamp>
  foes: Foe[]
  /** Who still has to set off in this wave, and when. */
  due: { kind: Kind; at: number }[]
  clock: number
  wave: number
  running: boolean
  coins: number
  lives: number
  beaten: number
}
export type Event = { kind: 'flash'; light: Light } | { kind: 'beaten' | 'through'; x: number; y: number; coins: number } | { kind: 'wave' | 'won' | 'lost' }

export function start(level: number): State {
  const map = MAPS[(level - 1) % MAPS.length]!
  let cell = map.from
  const path = [cell]
  for (const move of map.way) path.push((cell += { U: -COLS, D: COLS, L: -1, R: 1 }[move]!))
  return { level, path, lamps: new Map(), foes: [], due: [], clock: 0, wave: 0, running: false, coins: 130, lives: 10, beaten: 0 }
}

/** The middle of a foe, in squares. */
export function place(s: State, far: number): { x: number; y: number } {
  const i = Math.max(0, Math.min(s.path.length - 1, Math.floor(far)))
  const a = s.path[i]!
  const b = s.path[Math.min(s.path.length - 1, i + 1)]!
  const k = far - i
  const x = (a % COLS) + ((b % COLS) - (a % COLS)) * k
  const y = Math.floor(a / COLS) + (Math.floor(b / COLS) - Math.floor(a / COLS)) * k
  return { x: x + 0.5, y: y + 0.5 }
}

export const canBuild = (s: State, cell: number): boolean => cell >= 0 && cell < COLS * ROWS && !s.path.includes(cell) && !s.lamps.has(cell)
export const range = (lamp: Pick<Lamp, 'kind' | 'level'>): number => LIGHTS[lamp.kind].range + (lamp.level - 1) * 0.25
export const power = (lamp: Pick<Lamp, 'kind' | 'level'>): number => LIGHTS[lamp.kind].power * [0, 1, 1.9, 3.3][lamp.level]!
export const upgradeCost = (lamp: Pick<Lamp, 'kind' | 'level'>): number => Math.round(LIGHTS[lamp.kind].cost * [0, 1, 1.8][lamp.level]!)
/** Selling gives back most of what was paid. */
export function refund(lamp: Pick<Lamp, 'kind' | 'level'>): number {
  let paid = LIGHTS[lamp.kind].cost
  for (let l = 1; l < lamp.level; l++) paid += upgradeCost({ kind: lamp.kind, level: l })
  return Math.round(paid * 0.7)
}

export function build(s: State, cell: number, kind: Light): boolean {
  if (!canBuild(s, cell) || s.coins < LIGHTS[kind].cost) return false
  s.coins -= LIGHTS[kind].cost
  s.lamps.set(cell, { kind, level: 1, wait: 0, flash: 0, aim: { x: 0, y: 0 } })
  return true
}
export function upgrade(s: State, cell: number): boolean {
  const lamp = s.lamps.get(cell)
  if (!lamp || lamp.level >= TOP || s.coins < upgradeCost(lamp)) return false
  s.coins -= upgradeCost(lamp)
  lamp.level++
  return true
}
export function sell(s: State, cell: number): boolean {
  const lamp = s.lamps.get(cell)
  if (!lamp) return false
  s.coins += refund(lamp)
  return s.lamps.delete(cell)
}

/** Who comes in a wave. The last one brings a giant. */
export function call(s: State, rng: Rng): void {
  if (s.running || s.wave >= WAVES) return
  s.wave++
  s.running = true
  s.clock = 0
  s.due = []
  let budget = 5 + s.wave * 2.2
  let at = 0
  if (s.wave === WAVES) {
    s.due.push({ kind: 'giant', at: 3 })
    budget -= 6
  }
  while (budget > 0) {
    const kind = rng.pick(s.wave < 2 ? (['shade'] as const) : s.wave < 4 ? (['shade', 'shade', 'runner'] as const) : (['shade', 'runner', 'runner', 'brute'] as const))
    s.due.push({ kind, at })
    budget -= KINDS[kind].cost
    at += rng.range(0.45, 0.95) * (kind === 'brute' ? 1.6 : 1)
  }
  s.due.sort((a, b) => a.at - b.at)
}

export function step(s: State, dt: number): Event[] {
  if (!s.running || s.lives <= 0) return []
  const out: Event[] = []
  s.clock += dt
  const tough = 1.2 ** (s.wave - 1) * (1 + (s.level - 1) * 0.13)
  while (s.due.length && s.due[0]!.at <= s.clock) {
    const { kind } = s.due.shift()!
    const hp = Math.round(KINDS[kind].hp * tough)
    s.foes.push({ kind, far: 0, hp, max: hp, slow: 0 })
  }
  for (const f of s.foes) {
    f.slow = Math.max(0, f.slow - dt)
    f.far += KINDS[f.kind].speed * (f.slow ? 0.5 : 1) * dt
    if (f.far < s.path.length - 1) continue
    const { x, y } = place(s, f.far)
    f.hp = 0
    s.lives = Math.max(0, s.lives - (f.kind === 'giant' ? 5 : f.kind === 'brute' ? 2 : 1))
    out.push({ kind: 'through', x, y, coins: 0 })
  }
  s.foes = s.foes.filter((f) => f.hp > 0)
  for (const [cell, lamp] of s.lamps) {
    lamp.wait -= dt
    lamp.flash = Math.max(0, lamp.flash - dt)
    if (lamp.wait > 0) continue
    const cx = (cell % COLS) + 0.5
    const cy = Math.floor(cell / COLS) + 0.5
    const near = s.foes.filter((f) => {
      const at = place(s, f.far)
      return f.hp > 0 && Math.hypot(at.x - cx, at.y - cy) <= range(lamp)
    })
    if (!near.length) continue
    // The one that has come farthest is the most urgent.
    const goals = lamp.kind === 'frost' ? near : [near.reduce((a, b) => (b.far > a.far ? b : a))]
    lamp.wait = LIGHTS[lamp.kind].rest
    lamp.flash = 0.16
    lamp.aim = place(s, goals[0]!.far)
    out.push({ kind: 'flash', light: lamp.kind })
    for (const f of goals) {
      f.hp -= power(lamp)
      if (lamp.kind === 'frost') f.slow = 1.1 + lamp.level * 0.3
      if (f.hp > 0) continue
      const coins = KINDS[f.kind].coins
      s.coins += coins
      s.beaten++
      out.push({ kind: 'beaten', ...place(s, f.far), coins })
    }
  }
  s.foes = s.foes.filter((f) => f.hp > 0)
  if (s.lives <= 0) return [...out, { kind: 'lost' }]
  if (!s.due.length && !s.foes.length) {
    s.running = false
    s.coins += 20 + s.wave * 4
    out.push({ kind: s.wave === WAVES ? 'won' : 'wave' })
  }
  return out
}
