import type { Rng } from '../../engine/rng.ts'

export interface Switch {
  x: number
  y: number
  /** What each side leads to: a switch, or a station written as -1 - its number. */
  ways: [number, number]
  side: 0 | 1
}
export interface Station {
  x: number
  y: number
  hue: number
}
export interface Train {
  hue: number
  /** The switch it is heading for, or the station when it is past them all. */
  to: number
  /** The point it left last. */
  from: { x: number; y: number }
  /** Units along this piece of track. */
  along: number
}
export interface State {
  switches: Switch[]
  stations: Station[]
  trains: Train[]
  /** Colours still to come. */
  due: number[]
  wait: number
  home: number
  total: number
  wrong: number
  speed: number
  gap: number
}
export type Event = { kind: 'home' | 'wrong'; station: number; hue: number } | { kind: 'won' | 'lost' | 'depart' }
export const MISTAKES = 3
/** The tunnel every train comes out of. */
export const TUNNEL = { x: 180, y: 34 }

export const stationsAt = (level: number): number => Math.min(6, 2 + Math.ceil(level / 2))

export function start(level: number, rng: Rng): State {
  const count = stationsAt(level)
  const stations = Array.from({ length: count }, (_, i): Station => ({ x: (360 / count) * (i + 0.5), y: 560, hue: 0 }))
  const hues = rng.shuffle([0, 1, 2, 3, 4, 5]).slice(0, count)
  stations.forEach((s, i) => (s.hue = hues[i]!))
  const switches: Switch[] = []
  // Splits a run of stations in two again and again; lines can never cross this way.
  const branch = (from: number, to: number, y: number): number => {
    if (from === to) return -1 - from
    const at = switches.length
    switches.push({ x: (stations[from]!.x + stations[to]!.x) / 2, y, ways: [0, 0], side: rng.int(2) as 0 | 1 })
    const cut = from + 1 + rng.int(to - from)
    const steps = to - from
    const down = y + Math.min(130, (500 - y) / Math.max(1, steps))
    switches[at]!.ways = [branch(from, cut - 1, down), branch(cut, to, down + (rng.chance(0.5) ? 14 : 0))]
    return at
  }
  branch(0, count - 1, 130)
  const total = 8 + level
  // The first ones go to every station once, so each colour is seen.
  const due = rng.shuffle([...hues, ...Array.from({ length: total - count }, () => rng.pick(hues))])
  const speed = 64 + Math.min(level, 18) * 4
  return { switches, stations, trains: [], due, wait: 0.8, home: 0, total, wrong: 0, speed, gap: Math.max(180, 210 - level * 3) }
}

const point = (s: State, to: number): { x: number; y: number } => (to >= 0 ? s.switches[to]! : s.stations[-1 - to]!)
export function where(s: State, train: Train): { x: number; y: number; turn: number } {
  const to = point(s, train.to)
  const long = Math.hypot(to.x - train.from.x, to.y - train.from.y) || 1
  const k = train.along / long
  return { x: train.from.x + (to.x - train.from.x) * k, y: train.from.y + (to.y - train.from.y) * k, turn: Math.atan2(to.y - train.from.y, to.x - train.from.x) }
}

export const toggle = (s: State, i: number): void => void (s.switches[i]!.side = s.switches[i]!.side ? 0 : 1)

export function step(s: State, dt: number, rng: Rng): Event[] {
  const out: Event[] = []
  s.wait -= dt
  if (s.wait <= 0 && s.due.length) {
    s.trains.push({ hue: s.due.shift()!, to: 0, from: { ...TUNNEL }, along: 0 })
    s.wait = (s.gap / s.speed) * rng.range(1, 1.35)
    out.push({ kind: 'depart' })
  }
  for (const train of [...s.trains]) {
    train.along += s.speed * dt
    const to = point(s, train.to)
    const long = Math.hypot(to.x - train.from.x, to.y - train.from.y)
    if (train.along < long) continue
    if (train.to >= 0) {
      const sw = s.switches[train.to]!
      train.along -= long
      train.from = { x: sw.x, y: sw.y }
      train.to = sw.ways[sw.side]
      continue
    }
    const station = -1 - train.to
    s.trains.splice(s.trains.indexOf(train), 1)
    if (s.stations[station]!.hue === train.hue) s.home++
    else s.wrong++
    out.push({ kind: s.stations[station]!.hue === train.hue ? 'home' : 'wrong', station, hue: train.hue })
  }
  if (s.wrong >= MISTAKES) out.push({ kind: 'lost' })
  else if (!s.due.length && !s.trains.length) out.push({ kind: 'won' })
  return out
}

/** Which way a switch must point for a colour, or null when that station is not below it. */
export function wayTo(s: State, i: number, hue: number): 0 | 1 | null {
  const below = (to: number): boolean => (to < 0 ? s.stations[-1 - to]!.hue === hue : s.switches[to]!.ways.some(below))
  const side = s.switches[i]!.ways.findIndex(below)
  return side < 0 ? null : (side as 0 | 1)
}
