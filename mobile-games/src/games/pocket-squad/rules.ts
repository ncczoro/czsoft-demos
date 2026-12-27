import type { Rng } from '../../engine/rng.ts'

export const ROUNDS = 10
export const LIVES = 4
export const PURSE = 10
export const PRICE = 3
export const LINE = 5
/** Copies of an animal needed for level 2 and level 3. */
export const LEVELS = [0, 1, 3, 6]

export type Kind = 'hedgehog' | 'duck' | 'fox' | 'turtle' | 'bee' | 'bear' | 'owl' | 'frog'
/** `from` is the round in which an animal first turns up in the shop. */
export const KINDS: Record<Kind, { hit: number; hp: number; from: number }> = {
  hedgehog: { hit: 2, hp: 2, from: 1 },
  duck: { hit: 1, hp: 3, from: 1 },
  bee: { hit: 2, hp: 1, from: 1 },
  frog: { hit: 2, hp: 2, from: 1 },
  turtle: { hit: 1, hp: 4, from: 2 },
  fox: { hit: 4, hp: 2, from: 3 },
  owl: { hit: 2, hp: 4, from: 4 },
  bear: { hit: 4, hp: 5, from: 5 },
}
export const ALL = Object.keys(KINDS) as Kind[]

export interface Animal {
  kind: Kind
  hit: number
  hp: number
  /** Copies in it; decides the level. */
  copies: number
}
export type Line = (Animal | null)[]
export interface State {
  round: number
  lives: number
  won: number
  coins: number
  line: Line
  shop: (Animal | null)[]
}

export const fresh = (kind: Kind): Animal => ({ kind, hit: KINDS[kind].hit, hp: KINDS[kind].hp, copies: 1 })
export const levelOf = (a: Animal): number => (a.copies >= LEVELS[3]! ? 3 : a.copies >= LEVELS[2]! ? 2 : 1)

export function stock(s: State, rng: Rng): void {
  const open = ALL.filter((k) => KINDS[k].from <= s.round)
  s.shop = Array.from({ length: 3 }, () => fresh(rng.pick(open)))
}
export function start(rng: Rng): State {
  const s: State = { round: 1, lives: LIVES, won: 0, coins: PURSE, line: Array(LINE).fill(null), shop: [] }
  stock(s, rng)
  return s
}
export function reroll(s: State, rng: Rng): boolean {
  if (s.coins < 1) return false
  s.coins--
  stock(s, rng)
  return true
}

/** Puts a copy into an animal of the same kind: the better numbers of the two, and one more of each. */
function join(into: Animal, other: Animal): void {
  into.hit = Math.min(50, Math.max(into.hit, other.hit) + 1)
  into.hp = Math.min(50, Math.max(into.hp, other.hp) + 1)
  into.copies = Math.min(LEVELS[3]!, into.copies + other.copies)
}
export const canJoin = (a: Animal | null | undefined, b: Animal | null | undefined): boolean => !!a && !!b && a !== b && a.kind === b.kind && levelOf(a) < 3 && levelOf(b) < 3

export function buy(s: State, i: number, to: number, rng: Rng): boolean {
  const animal = s.shop[i]
  if (!animal || s.coins < PRICE) return false
  const there = s.line[to]
  if (there && !canJoin(there, animal)) return false
  s.coins -= PRICE
  s.shop[i] = null
  if (there) join(there, animal)
  else s.line[to] = animal
  // A frog brings a present for someone else in the line.
  if (animal.kind === 'frog') {
    const lucky = s.line.filter((a) => a && a !== animal && a !== there)
    if (lucky.length) {
      const a = rng.pick(lucky)!
      const n = levelOf(there ?? animal)
      a.hit = Math.min(50, a.hit + n)
      a.hp = Math.min(50, a.hp + n)
    }
  }
  return true
}
/** Moves within the line: into a free place, onto a twin to join, or swaps. */
export function shift(s: State, from: number, to: number): boolean {
  const a = s.line[from]
  if (!a || from === to) return false
  const b = s.line[to] ?? null
  if (canJoin(a, b)) {
    join(b!, a)
    s.line[from] = null
  } else {
    s.line[to] = a
    s.line[from] = b
  }
  return true
}
export function sell(s: State, i: number): boolean {
  const a = s.line[i]
  if (!a) return false
  s.line[i] = null
  s.coins += levelOf(a)
  return true
}

export type Beat =
  | { kind: 'start' | 'clash' }
  | { kind: 'gift' | 'zap' | 'grow'; side: 0 | 1; at: number; to?: number }
  | { kind: 'faint'; side: 0 | 1; at: number }
export interface Fighter extends Animal {
  id: number
}
export interface Frame {
  beat: Beat
  /** Both teams after this beat; the first of each stands in front. */
  teams: [Fighter[], Fighter[]]
}
export interface Fight {
  frames: Frame[]
  /** 1 when the first team wins, -1 when it loses, 0 for a draw. */
  result: number
}

/** The whole fight, worked out at once and then shown step by step. There is no chance in it. */
export function fight(mine: Line, theirs: Line): Fight {
  let id = 0
  const copy = (line: Line): Fighter[] => line.filter((a): a is Animal => !!a).map((a) => ({ ...a, id: id++ }))
  const teams: [Fighter[], Fighter[]] = [copy(mine), copy(theirs)]
  const frames: Frame[] = []
  const show = (beat: Beat) => frames.push({ beat, teams: [teams[0].map((a) => ({ ...a })), teams[1].map((a) => ({ ...a }))] })
  const hurt = (side: 0 | 1, at: number, power: number) => {
    const a = teams[side][at]
    if (!a) return
    a.hp -= a.kind === 'turtle' ? Math.max(1, power - levelOf(a)) : power
    if (a.kind === 'bear' && a.hp > 0) a.hit += levelOf(a)
  }
  // Everyone who has fainted leaves at the same moment, on both sides, and only then do their last acts count:
  // otherwise the team that is looked at first would have an edge.
  const clear = () => {
    for (;;) {
      const gone = ([0, 1] as const).flatMap((side) => teams[side].map((a, at) => ({ a, side, at })).filter(({ a }) => a.hp <= 0))
      if (!gone.length) return
      const places = gone.map(({ side, at }) => at - gone.filter((g) => g.side === side && g.at < at).length)
      for (const side of [0, 1] as const) teams[side] = teams[side].filter((a) => a.hp > 0)
      gone.forEach(({ a, side }, i) => {
        const heir = teams[side][places[i]!]
        if (a.kind !== 'bee' || !heir) return
        heir.hit += levelOf(a)
        heir.hp += levelOf(a) * 2
      })
      for (const { a, side } of gone) if (a.kind === 'hedgehog') hurt(side ? 0 : 1, 0, levelOf(a) * 2)
      gone.forEach(({ side }, i) => show({ kind: 'faint', side, at: places[i]! }))
    }
  }
  show({ kind: 'start' })
  // Before the first clash: ducks cheer on the one in front, foxes strike the last in line.
  for (const side of [0, 1] as const) teams[side].forEach((a, at) => {
    if (a.kind !== 'duck' || !at) return
    teams[side][at - 1]!.hit += levelOf(a)
    teams[side][at - 1]!.hp += levelOf(a)
    show({ kind: 'gift', side, at, to: at - 1 })
  })
  const foxes = ([0, 1] as const).flatMap((side) => teams[side].map((a, at) => ({ a, side, at })).filter(({ a }) => a.kind === 'fox'))
  for (const { a, side, at } of foxes) {
    const other = side ? 0 : 1
    const last = teams[other].length - 1
    hurt(other, last, levelOf(a) * 2)
    show({ kind: 'zap', side, at, to: last })
  }
  clear()
  for (let round = 0; round < 60 && teams[0].length && teams[1].length; round++) {
    const [a, b] = [teams[0][0]!, teams[1][0]!]
    const [x, y] = [a.hit, b.hit]
    hurt(0, 0, y)
    hurt(1, 0, x)
    show({ kind: 'clash' })
    clear()
  }
  return { frames, result: Math.sign(teams[0].length - teams[1].length) }
}

/** What a sensible shopper does with the coins of one round. Rivals are made this way, so they play by the same rules. */
export function shopWell(s: State, rng: Rng, skill = 1): void {
  for (let tries = 0; tries < 40; tries++) {
    // Twins first.
    const twin = s.shop.findIndex((a) => s.line.some((b) => canJoin(a, b)))
    if (twin >= 0 && s.coins >= PRICE) {
      buy(s, twin, s.line.findIndex((b) => canJoin(s.shop[twin], b)), rng)
      continue
    }
    const strength = (a: Animal | null) => (a ? a.hit + a.hp : 0)
    const free = s.line.indexOf(null)
    const best = s.shop.map((a, i) => ({ i, a })).sort((a, b) => strength(b.a) - strength(a.a))[0]
    if (s.coins < PRICE || !best?.a) {
      if (s.coins >= PRICE + 1 && reroll(s, rng)) continue
      break
    }
    if (free >= 0) {
      buy(s, best.i, free, rng)
      continue
    }
    const weak = s.line.map((a, i) => ({ i, a })).sort((a, b) => strength(a.a) - strength(b.a))[0]!
    if (rng.chance(skill * 0.6) && strength(weak.a) + 1 < strength(best.a) && levelOf(weak.a!) === 1) {
      sell(s, weak.i)
      buy(s, best.i, weak.i, rng)
    } else if (!reroll(s, rng)) break
  }
  // Strong ones to the front, helpers behind them.
  const order = (a: Animal | null) => (!a ? 99 : a.kind === 'duck' || a.kind === 'owl' ? 20 - a.hp : -a.hp - a.hit)
  s.line.sort((a, b) => order(a) - order(b))
}

/** Owls teach the one in front of them when a round is over. */
function lesson(s: State): void {
  s.line.forEach((a, i) => {
    const pupil = s.line[i - 1]
    if (a?.kind !== 'owl' || !pupil) return
    pupil.hit = Math.min(50, pupil.hit + levelOf(a))
    pupil.hp = Math.min(50, pupil.hp + levelOf(a))
  })
}

export function nextRound(s: State, result: number, rng: Rng): 'won' | 'lost' | null {
  if (result > 0) s.won++
  if (result < 0) s.lives--
  if (s.lives <= 0) return 'lost'
  if (s.round === ROUNDS) return 'won'
  lesson(s)
  s.round++
  s.coins = PURSE
  stock(s, rng)
  return null
}

/** The line a rival has built by a given round, with a few coins less to spend. */
export function rival(round: number, rng: Rng, less = 1): Line {
  const s = start(rng)
  for (;;) {
    s.coins -= less
    shopWell(s, rng, 0.5)
    if (s.round === round) return s.line.map((a) => a && { ...a })
    nextRound(s, 0, rng)
  }
}
