import type { Rng } from '../../engine/rng.ts'

/** The goal's mouth, in stage units. */
export const GOAL = { left: 46, right: 314, top: 128, foot: 238 }
export const KICKS = 5
export interface Spot {
  x: number
  y: number
}
/** Six places to dive to: left, middle, right, low and high. */
export const ZONES: Spot[] = [0, 1, 2, 3, 4, 5].map((i) => ({ x: 180 + ((i % 3) - 1) * 84, y: i < 3 ? 156 : 210 }))
export const zoneAt = (p: Spot): number => (p.x < 138 ? 0 : p.x < 222 ? 1 : 2) + (p.y < 183 ? 0 : 3)

/** The keeper's hands reach this far from where he dives. */
const REACH = { x: 47, y: 34 }
export type Outcome = 'goal' | 'saved' | 'wide'
export function outcome(ball: Spot, dive: number): Outcome {
  if (ball.x < GOAL.left + 6 || ball.x > GOAL.right - 6 || ball.y < GOAL.top + 6) return 'wide'
  const at = ZONES[dive]!
  return ((ball.x - at.x) / REACH.x) ** 2 + ((ball.y - at.y) / REACH.y) ** 2 <= 1 ? 'saved' : 'goal'
}

/** Where the ball really goes. `miss` is how far from the best moment the kick was, 0 to 1. */
export function flight(aim: Spot, miss: number, rng: Rng): Spot {
  const off = Math.max(0, miss - 0.12) * 74
  // A kick off its moment rises, as real ones do.
  return { x: aim.x + rng.range(-1, 1) * off * 1.3, y: Math.min(GOAL.foot - 10, aim.y - rng.range(-0.2, 1) * off) }
}

export interface Skill {
  /** How much the keeper trusts your habits. */
  learn: number
  /** How often the kicker's lean shows the true side. */
  honest: number
  /** Seconds you have to dive. */
  time: number
  /** How far the computer's own kicks stray. */
  miss: number
}
export const EASY: Skill = { learn: 0.9, honest: 0.85, time: 1.5, miss: 0.42 }
export const HARD: Skill = { learn: 4.5, honest: 0.55, time: 1.05, miss: 0.16 }

/** Picks a zone at random, weighted by how often and how lately it was used. */
function lean(past: readonly number[], trust: number, rng: Rng, away = false): number {
  const weight = ZONES.map((_, z) => {
    let w = 1
    past.forEach((p, i) => {
      const fresh = 0.78 ** (past.length - 1 - i)
      if (p === z) w += trust * fresh
      else if (p % 3 === z % 3) w += trust * fresh * 0.35
    })
    return away ? 1 / w : w
  })
  let n = rng.next() * weight.reduce((a, b) => a + b, 0)
  return Math.max(0, weight.findIndex((w) => (n -= w) < 0))
}
/** The computer's keeper looks at where you have kicked. */
export const keeper = (kicked: readonly number[], skill: Skill, rng: Rng): number => lean(kicked, skill.learn, rng)

export interface Kick {
  zone: number
  ball: Spot
  /** −1, 0 or 1: the side the kicker leans to while running up. */
  side: number
}
/** The computer's kick: away from where you like to dive, and with a lean that is usually honest. */
export function kicker(dived: readonly number[], skill: Skill, rng: Rng): Kick {
  const zone = lean(dived, skill.learn * 0.5, rng, true)
  const true_ = (zone % 3) - 1
  const other = rng.pick([-1, 0, 1].filter((d) => d !== true_))
  const at = ZONES[zone]!
  const aim = { x: at.x + rng.range(-10, 10) + true_ * 12, y: at.y + rng.range(-8, 8) }
  return { zone, ball: flight(aim, rng.next() * skill.miss, rng), side: rng.chance(skill.honest) ? true_ : other }
}

export interface State {
  /** One list each, in order: did the kick go in? */
  marks: [boolean[], boolean[]]
  turn: 0 | 1
  kicked: number[]
  dived: number[]
}
export const start = (): State => ({ marks: [[], []], turn: 0, kicked: [], dived: [] })
export const goals = (s: State, side: 0 | 1): number => s.marks[side].filter(Boolean).length

/** Over as soon as one side can no longer catch up; after five each, the first lead decides. */
export function winner(s: State): 0 | 1 | null {
  const [a, b] = s.marks
  const lead = goals(s, 0) - goals(s, 1)
  if (a.length <= KICKS && b.length <= KICKS) {
    if (lead > KICKS - b.length) return 0
    if (-lead > KICKS - a.length) return 1
    if (a.length < KICKS || b.length < KICKS) return null
  }
  return a.length === b.length && lead ? (lead > 0 ? 0 : 1) : null
}
export function record(s: State, scored: boolean, zone: number): void {
  s.marks[s.turn].push(scored)
  ;(s.turn ? s.dived : s.kicked).push(zone)
  s.turn = s.turn ? 0 : 1
}
