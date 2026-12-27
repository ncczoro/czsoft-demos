import type { Rng } from '../../engine/rng.ts'

/** Seconds until dawn, when the night is won. */
export const DAWN = 180
export const POWERS = ['spark', 'haste', 'orbit', 'pulse', 'swift', 'magnet', 'heart'] as const
export type Power = (typeof POWERS)[number]
/** How often one power can be taken. */
export const MOST = 5
/** Never more than this many at once, so an old phone keeps up. */
const CROWD = 90

export type Kind = 'blob' | 'bat' | 'stone'
export const KINDS: Record<Kind, { hp: number; speed: number; r: number; hurt: number; worth: number }> = {
  blob: { hp: 2, speed: 54, r: 13, hurt: 1, worth: 1 },
  bat: { hp: 1, speed: 132, r: 10, hurt: 1, worth: 1 },
  stone: { hp: 9, speed: 40, r: 18, hurt: 2, worth: 4 },
}
export interface Foe {
  kind: Kind
  x: number
  y: number
  hp: number
  /** Seconds it stays white after a hit. */
  hit: number
  /** Seconds until a circling star can hurt it again. */
  rest: number
  /** The last pulse that touched it. */
  pulse: number
}
export interface State {
  time: number
  x: number
  y: number
  hp: number
  max: number
  /** Seconds in which nothing hurts, right after a hit. */
  safe: number
  foes: Foe[]
  shots: { x: number; y: number; vx: number; vy: number; life: number }[]
  gems: { x: number; y: number; worth: number }[]
  powers: Record<Power, number>
  xp: number
  level: number
  /** Upgrades to choose from. Time stands still until one is taken. */
  offer: Power[] | null
  fire: number
  ring: number
  /** Radius of the pulse that is running, or 0. */
  wave: number
  pulses: number
  turn: number
  spawn: number
  beaten: number
}
export type Event = 'shot' | 'beaten' | 'hurt' | 'gem' | 'level' | 'pulse' | 'dawn' | 'over'

export const start = (): State => ({
  time: 0,
  x: 0,
  y: 0,
  hp: 6,
  max: 6,
  safe: 0,
  foes: [],
  shots: [],
  gems: [],
  powers: { spark: 0, haste: 0, orbit: 0, pulse: 0, swift: 0, magnet: 0, heart: 0 },
  xp: 0,
  level: 1,
  offer: null,
  fire: 0.4,
  ring: 2,
  wave: 0,
  pulses: 0,
  turn: 0,
  spawn: 0,
  beaten: 0,
})

export const need = (level: number): number => 3 + level * 3
export const reach = (s: State): number => 74 + s.powers.pulse * 15
/** Where the circling stars are now. */
export const orbit = (s: State): { x: number; y: number }[] =>
  Array.from({ length: s.powers.orbit }, (_, i) => {
    const a = s.turn + (i * Math.PI * 2) / s.powers.orbit
    return { x: s.x + Math.cos(a) * 60, y: s.y + Math.sin(a) * 60 }
  })

export function take(s: State, power: Power): void {
  if (!s.offer?.includes(power)) return
  s.powers[power]++
  if (power === 'heart') {
    s.max++
    s.hp = Math.min(s.max, s.hp + 3)
  }
  s.offer = null
}

function appear(s: State, kind: Kind, angle: number): void {
  if (s.foes.length >= CROWD) return
  // Tougher as the night goes on.
  const hp = Math.round(KINDS[kind].hp * (1 + s.time / 80))
  s.foes.push({ kind, x: s.x + Math.cos(angle) * 390, y: s.y + Math.sin(angle) * 390, hp, hit: 0, rest: 0, pulse: 0 })
}

/** One step of the night; `dx` and `dy` are where the keeper walks, at most 1 long. */
export function step(s: State, dt: number, dx: number, dy: number, rng: Rng): Event[] {
  if (s.offer || s.hp <= 0 || s.time >= DAWN) return []
  const out: Event[] = []
  const was = s.time
  s.time += dt
  if (s.time >= DAWN) return ['dawn']
  const pace = 116 * (1 + s.powers.swift * 0.1)
  s.x += dx * pace * dt
  s.y += dy * pace * dt
  s.safe = Math.max(0, s.safe - dt)
  s.turn += dt * 2.6

  s.spawn -= dt
  if (s.spawn <= 0) {
    s.spawn = Math.max(0.17, 1 - s.time / 170)
    const roll = rng.next()
    appear(s, s.time > 70 && roll < 0.12 ? 'stone' : s.time > 25 && roll < 0.42 ? 'bat' : 'blob', rng.range(0, Math.PI * 2))
  }
  // Every 40 seconds a ring of them closes in from all sides.
  if (Math.floor(s.time / 40) > Math.floor(was / 40)) for (let i = 0; i < 24; i++) appear(s, s.time > 100 ? 'bat' : 'blob', (i * Math.PI * 2) / 24)

  s.fire -= dt
  if (s.fire <= 0) {
    const near = s.foes
      .map((f) => ({ f, d: Math.hypot(f.x - s.x, f.y - s.y) }))
      .filter(({ d }) => d < 280)
      .sort((a, b) => a.d - b.d)
      .slice(0, 1 + s.powers.spark)
    if (near.length) {
      s.fire = 0.62 * 0.84 ** s.powers.haste
      for (const { f, d } of near) s.shots.push({ x: s.x, y: s.y, vx: ((f.x - s.x) / d) * 420, vy: ((f.y - s.y) / d) * 420, life: 0.85 })
      out.push('shot')
    }
  }
  if (s.powers.pulse) {
    s.ring -= dt
    if (s.ring <= 0) {
      s.ring = 3.4 - s.powers.pulse * 0.35
      s.wave = 1
      s.pulses++
      out.push('pulse')
    }
    if (s.wave) s.wave = s.wave + 330 * dt > reach(s) ? 0 : s.wave + 330 * dt
  }

  const hit = (f: Foe, power: number) => {
    f.hp -= power
    f.hit = 0.12
  }
  for (const shot of s.shots) {
    shot.x += shot.vx * dt
    shot.y += shot.vy * dt
    shot.life -= dt
    const f = s.foes.find((f) => f.hp > 0 && Math.hypot(f.x - shot.x, f.y - shot.y) < KINDS[f.kind].r + 5)
    if (!f) continue
    hit(f, 1)
    shot.life = 0
  }
  s.shots = s.shots.filter((shot) => shot.life > 0)

  const stars = orbit(s)
  for (const [i, f] of s.foes.entries()) {
    const look = KINDS[f.kind]
    const gx = s.x - f.x
    const gy = s.y - f.y
    const gap = Math.hypot(gx, gy) || 1
    f.hit = Math.max(0, f.hit - dt)
    f.rest = Math.max(0, f.rest - dt)
    // Left far behind: it comes back from the other side.
    if (gap > 470) {
      f.x = s.x + gx * 0.8
      f.y = s.y + gy * 0.8
      continue
    }
    const back = f.hit > 0 ? -0.7 : 1
    f.x += (gx / gap) * look.speed * back * dt
    f.y += (gy / gap) * look.speed * back * dt
    // They push each other aside, so a crowd looks like a crowd.
    for (let j = i + 1; j < s.foes.length; j++) {
      const other = s.foes[j]!
      const ox = f.x - other.x
      const oy = f.y - other.y
      const room = (look.r + KINDS[other.kind].r) * 0.85
      if (Math.abs(ox) > room || Math.abs(oy) > room) continue
      const d = Math.hypot(ox, oy) || 1
      if (d > room) continue
      const push = ((room - d) / d) * 0.25
      f.x += ox * push
      f.y += oy * push
      other.x -= ox * push
      other.y -= oy * push
    }
    if (!f.rest && stars.some((star) => Math.hypot(f.x - star.x, f.y - star.y) < look.r + 9)) {
      hit(f, 1 + Math.floor(s.powers.orbit / 3))
      f.rest = 0.4
    }
    if (s.wave && f.pulse !== s.pulses && gap < s.wave + look.r) {
      f.pulse = s.pulses
      hit(f, 1 + Math.floor(s.powers.pulse / 2))
    }
    if (gap < look.r + 9 && !s.safe && f.hp > 0) {
      s.hp -= look.hurt
      s.safe = 0.9
      out.push('hurt')
      if (s.hp <= 0) return [...out, 'over']
    }
  }
  s.foes = s.foes.filter((f) => {
    if (f.hp > 0) return true
    s.beaten++
    s.gems.push({ x: f.x, y: f.y, worth: KINDS[f.kind].worth })
    out.push('beaten')
    return false
  })
  // Old gems melt into newer ones instead of piling up.
  while (s.gems.length > 70) s.gems[0]!.worth += s.gems.splice(1, 1)[0]!.worth

  const pull = 48 + s.powers.magnet * 30
  s.gems = s.gems.filter((gem) => {
    const gx = s.x - gem.x
    const gy = s.y - gem.y
    const gap = Math.hypot(gx, gy) || 1
    if (gap < 15) {
      s.xp += gem.worth
      out.push('gem')
      return false
    }
    if (gap < pull) {
      gem.x += (gx / gap) * 300 * dt
      gem.y += (gy / gap) * 300 * dt
    }
    return true
  })
  if (s.xp >= need(s.level)) {
    s.xp -= need(s.level)
    s.level++
    const open = POWERS.filter((p) => s.powers[p] < MOST)
    if (open.length) {
      s.offer = rng.shuffle([...open]).slice(0, 3)
      out.push('level')
    }
  }
  return out
}
