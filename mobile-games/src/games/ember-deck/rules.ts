import type { Rng } from '../../engine/rng.ts'

export interface Card {
  cost: number
  hit?: number
  times?: number
  block?: number
  /** Hurts at the start of the enemy's turn, then fades by one. */
  burn?: number
  /** Turns in which the enemy hits a quarter less hard. */
  weak?: number
  draw?: number
  heal?: number
  /** Added to every hit for the rest of the fight. */
  power?: number
  /** Hits for as much as you block. */
  bash?: true
  /** Doubles the burn. */
  fan?: true
  /** Leaves the deck until the next fight. */
  once?: true
}
export const CARDS = {
  spark: { cost: 1, hit: 6 },
  shield: { cost: 1, block: 5 },
  torch: { cost: 1, hit: 4, burn: 3 },
  ember: { cost: 0, hit: 4 },
  twins: { cost: 1, hit: 4, times: 2 },
  blaze: { cost: 2, hit: 15 },
  comet: { cost: 3, hit: 26 },
  bash: { cost: 1, bash: true },
  wildfire: { cost: 2, burn: 8 },
  fan: { cost: 1, fan: true, once: true },
  wall: { cost: 2, block: 14 },
  ring: { cost: 1, block: 7, draw: 1 },
  smoke: { cost: 1, block: 4, weak: 2 },
  kindle: { cost: 1, power: 2, once: true },
  gust: { cost: 1, draw: 3 },
  warmth: { cost: 1, block: 4, heal: 4, once: true },
} satisfies Record<string, Card>
export type CardId = keyof typeof CARDS
export const card = (id: CardId): Card => CARDS[id]
export const FIRST: CardId[] = ['spark', 'spark', 'spark', 'spark', 'shield', 'shield', 'shield', 'shield', 'torch', 'ring']
const POOL = (Object.keys(CARDS) as CardId[]).filter((id) => id !== 'spark' && id !== 'shield')

/** What an enemy is about to do; it shows this before your turn. */
export interface Intent {
  hit?: number
  times?: number
  block?: number
  power?: number
}
export type FoeKind = 'puff' | 'wolf' | 'owl' | 'golem' | 'witch' | 'king'
export const FOES: Record<FoeKind, { hp: number; does: Intent[] }> = {
  puff: { hp: 24, does: [{ hit: 6 }, { hit: 4, block: 5 }, { hit: 8 }] },
  wolf: { hp: 34, does: [{ hit: 4, times: 2 }, { hit: 10 }, { power: 2, block: 6 }] },
  owl: { hp: 40, does: [{ hit: 3, times: 3 }, { block: 9, hit: 5 }, { hit: 12 }] },
  golem: { hp: 60, does: [{ block: 10, power: 1 }, { hit: 13 }, { hit: 9, block: 6 }] },
  witch: { hp: 54, does: [{ hit: 5, times: 2 }, { power: 3 }, { hit: 14 }, { block: 12, hit: 6 }] },
  king: { hp: 120, does: [{ hit: 12 }, { hit: 5, times: 3 }, { block: 14, power: 2 }, { hit: 20 }] },
}
/** Nine fights; the fourth is a hard one and the last is the king. */
export const ROAD: { kind: FoeKind; grow: number }[] = [
  { kind: 'puff', grow: 1 },
  { kind: 'wolf', grow: 1 },
  { kind: 'owl', grow: 1 },
  { kind: 'golem', grow: 1.1 },
  { kind: 'wolf', grow: 1.45 },
  { kind: 'witch', grow: 1.1 },
  { kind: 'owl', grow: 1.6 },
  { kind: 'golem', grow: 1.45 },
  { kind: 'king', grow: 1.15 },
]
export const ENERGY = 3
export const HAND = 5
/** More would leave each card less than a finger's width on a phone. */
export const MOST = 7

export interface State {
  fight: number
  hp: number
  max: number
  block: number
  energy: number
  power: number
  /** Every card owned. The three piles below are made from it for each fight. */
  deck: CardId[]
  draw: CardId[]
  hand: CardId[]
  discard: CardId[]
  foe: { kind: FoeKind; hp: number; max: number; block: number; burn: number; weak: number; power: number; turn: number; grow: number }
  phase: 'play' | 'reward' | 'won' | 'lost'
  offer: CardId[]
}
export type Event = { kind: 'hit' | 'burn' | 'hurt' | 'heal'; power: number } | { kind: 'block' | 'foeblock' | 'power' | 'draw' | 'down' | 'dead' }

export function intent(s: State): Intent & { power?: number } {
  const { kind, turn, power, weak, grow } = s.foe
  const list = FOES[kind].does
  const it = list[turn % list.length]!
  const hit = it.hit === undefined ? undefined : Math.floor((it.hit * (1 + (grow - 1) * 0.6) + power) * (weak ? 0.75 : 1))
  return { ...it, hit, block: it.block && Math.round(it.block * grow) }
}

function take(s: State, count: number, rng: Rng): void {
  for (let i = 0; i < count && s.hand.length < MOST; i++) {
    if (!s.draw.length) {
      s.draw = rng.shuffle(s.discard)
      s.discard = []
    }
    const next = s.draw.pop()
    if (!next) return
    s.hand.push(next)
  }
}
function meet(s: State, rng: Rng): void {
  const { kind, grow } = ROAD[s.fight]!
  const hp = Math.round(FOES[kind].hp * grow)
  s.foe = { kind, hp, max: hp, block: 0, burn: 0, weak: 0, power: 0, turn: 0, grow }
  Object.assign(s, { block: 0, power: 0, energy: ENERGY, draw: rng.shuffle([...s.deck]), hand: [], discard: [], phase: 'play', offer: [] })
  take(s, HAND, rng)
}
export function start(rng: Rng): State {
  const s = { fight: 0, hp: 60, max: 60, deck: [...FIRST] } as State
  meet(s, rng)
  return s
}

function hurtFoe(s: State, power: number, out: Event[]): void {
  const through = Math.max(0, power - s.foe.block)
  s.foe.block = Math.max(0, s.foe.block - power)
  s.foe.hp -= through
  out.push({ kind: 'hit', power: through })
}
function fallen(s: State, out: Event[], rng: Rng): boolean {
  if (s.foe.hp > 0) return false
  out.push({ kind: 'down' })
  if (s.fight === ROAD.length - 1) s.phase = 'won'
  else {
    s.phase = 'reward'
    s.offer = rng.shuffle([...POOL]).slice(0, 3)
  }
  return true
}

export const playable = (s: State, i: number): boolean => s.phase === 'play' && !!s.hand[i] && card(s.hand[i]).cost <= s.energy

export function play(s: State, i: number, rng: Rng): Event[] | null {
  if (!playable(s, i)) return null
  const id = s.hand.splice(i, 1)[0]!
  const c = card(id)
  const out: Event[] = []
  s.energy -= c.cost
  if (c.hit) for (let n = 0; n < (c.times ?? 1); n++) hurtFoe(s, c.hit + s.power, out)
  if (c.bash) hurtFoe(s, s.block + s.power, out)
  if (c.burn) s.foe.burn += c.burn
  if (c.fan) s.foe.burn *= 2
  if (c.weak) s.foe.weak += c.weak
  if (c.block) {
    s.block += c.block
    out.push({ kind: 'block' })
  }
  if (c.heal) {
    s.hp = Math.min(s.max, s.hp + c.heal)
    out.push({ kind: 'heal', power: c.heal })
  }
  if (c.power) {
    s.power += c.power
    out.push({ kind: 'power' })
  }
  if (!c.once) s.discard.push(id)
  if (c.draw) {
    take(s, c.draw, rng)
    out.push({ kind: 'draw' })
  }
  fallen(s, out, rng)
  return out
}

/** The enemy burns, does what it showed, and the next turn begins. */
export function endTurn(s: State, rng: Rng): Event[] {
  if (s.phase !== 'play') return []
  const out: Event[] = []
  s.discard.push(...s.hand.splice(0))
  const foe = s.foe
  foe.block = 0
  if (foe.burn) {
    foe.hp -= foe.burn
    out.push({ kind: 'burn', power: foe.burn })
    foe.burn--
    if (fallen(s, out, rng)) return out
  }
  const it = intent(s)
  if (it.block) {
    foe.block += it.block
    out.push({ kind: 'foeblock' })
  }
  if (it.hit) for (let n = 0; n < (it.times ?? 1); n++) {
    const through = Math.max(0, it.hit - s.block)
    s.block = Math.max(0, s.block - it.hit)
    s.hp -= through
    out.push({ kind: 'hurt', power: through })
  }
  if (it.power) {
    foe.power += it.power
    out.push({ kind: 'power' })
  }
  foe.weak = Math.max(0, foe.weak - 1)
  foe.turn++
  if (s.hp <= 0) {
    s.phase = 'lost'
    out.push({ kind: 'dead' })
    return out
  }
  s.block = 0
  s.energy = ENERGY
  take(s, HAND, rng)
  return out
}

/** Takes one of the offered cards, or none, rests a little and goes on. */
export function choose(s: State, i: number | null, rng: Rng): void {
  if (s.phase !== 'reward') return
  if (i !== null && s.offer[i]) s.deck.push(s.offer[i])
  // The hard fight in the middle makes you stronger.
  if (s.fight === 3) s.max += 10
  s.hp = Math.min(s.max, s.hp + (s.fight === 3 ? 20 : 7))
  s.fight++
  meet(s, rng)
}
