import { Grid } from '../../engine/grid.ts'
import type { Rng } from '../../engine/rng.ts'

/** Six rooms of 4 × 3 with walls between them. */
export const COLS = 9
export const ROWS = 11
export const FLOORS = 10
const CELLS = COLS * ROWS
const DIRS = { left: -1, right: 1, up: -COLS, down: COLS } as const
export type Step = keyof typeof DIRS

export type Kind = 'slime' | 'bat' | 'bones' | 'ogre'
export const KINDS: Record<Kind, { hp: number; hurt: number; gold: number }> = {
  slime: { hp: 2, hurt: 1, gold: 2 },
  bat: { hp: 1, hurt: 1, gold: 2 },
  bones: { hp: 3, hurt: 2, gold: 4 },
  ogre: { hp: 6, hurt: 3, gold: 9 },
}
export type Thing = 'potion' | 'sword' | 'armour' | 'gold' | 'stairs'
export interface Foe {
  id: number
  kind: Kind
  at: number
  hp: number
  /** Slow ones act only when this is true, and show it. */
  ready: boolean
}
export interface State {
  floor: number
  walls: boolean[]
  things: Map<number, Thing>
  foes: Foe[]
  at: number
  hp: number
  max: number
  attack: number
  gold: number
  beaten: number
  seen: boolean[]
  turns: number
  over: 'won' | 'lost' | null
}
export type Event =
  | { kind: 'step' | 'wall' | 'stairs' | 'won' | 'lost' }
  | { kind: 'take'; thing: Thing; at: number }
  | { kind: 'strike'; at: number; power: number; dead: boolean }
  | { kind: 'hurt'; from: number; power: number }

const roomOf = (cell: number): number => (cell % COLS < 4 ? 0 : 1) + 2 * Math.floor(Math.floor(cell / COLS) / 4)
const inRoom = (cell: number): boolean => cell % COLS !== 4 && Math.floor(cell / COLS) % 4 !== 3

export function next(cell: number, dir: Step): number {
  if ((dir === 'left' && cell % COLS === 0) || (dir === 'right' && cell % COLS === COLS - 1)) return -1
  const to = cell + DIRS[dir]
  return to < 0 || to >= CELLS ? -1 : to
}
export const STEPS = Object.keys(DIRS) as Step[]

/** Steps from a cell to every other, or -1 where it cannot go. */
export function distances(walls: boolean[], from: number, blocked: (cell: number) => boolean = () => false): number[] {
  const far = Array<number>(CELLS).fill(-1)
  far[from] = 0
  const line = [from]
  for (const cell of line) {
    for (const dir of STEPS) {
      const to = next(cell, dir)
      if (to < 0 || walls[to] || far[to] !== -1 || blocked(to)) continue
      far[to] = far[cell]! + 1
      line.push(to)
    }
  }
  return far
}

/** Builds a floor: rooms joined by doors, so that every room can be reached. */
function dig(rng: Rng): boolean[] {
  const walls = Array.from({ length: CELLS }, (_, cell) => !inRoom(cell))
  const links: [number, number, number[]][] = []
  for (let room = 0; room < 6; room++) {
    const top = Math.floor(room / 2) * 4
    if (room % 2 === 0) links.push([room, room + 1, [0, 1, 2].map((r) => (top + r) * COLS + 4)])
    if (room < 4) links.push([room, room + 2, [0, 1, 2, 3].map((c) => (top + 3) * COLS + (room % 2) * 5 + c)])
  }
  const group = [0, 1, 2, 3, 4, 5]
  for (const [a, b, doors] of rng.shuffle(links)) {
    const joined = group[a] === group[b]
    if (joined && !rng.chance(0.4)) continue
    walls[rng.pick(doors)] = false
    const old = group[b]
    for (let i = 0; i < 6; i++) if (group[i] === old) group[i] = group[a]!
  }
  // A few pillars, but only where they cut nothing off, and never right behind a door.
  for (let i = 0; i < 9; i++) {
    const cell = rng.int(CELLS)
    if (walls[cell] || !inRoom(cell) || STEPS.some((dir) => !walls[next(cell, dir)] && !inRoom(next(cell, dir)))) continue
    walls[cell] = true
    const open = walls.findIndex((w) => !w)
    if (distances(walls, open).some((d, at) => d < 0 && !walls[at])) walls[cell] = false
  }
  return walls
}

/** Everyone who can turn up on a floor, weakest first. */
function crowd(floor: number, rng: Rng): Kind[] {
  const from: Kind[] = floor < 3 ? ['slime', 'slime', 'bat'] : floor < 6 ? ['slime', 'bat', 'bones'] : floor < 8 ? ['bat', 'bones', 'bones'] : ['bones', 'bones', 'ogre']
  return Array.from({ length: 4 + Math.floor(floor / 2) }, () => rng.pick(from))
}

export function enter(s: State, floor: number, rng: Rng): void {
  s.floor = floor
  s.walls = dig(rng)
  s.things = new Map()
  s.foes = []
  s.seen = Array<boolean>(CELLS).fill(false)
  const open = () => s.walls.flatMap((w, cell) => (w || !inRoom(cell) || s.things.has(cell) || cell === s.at || s.foes.some((f) => f.at === cell) ? [] : [cell]))
  s.at = -1
  s.at = rng.pick(open())
  const far = distances(s.walls, s.at)
  const away = open().sort((a, b) => far[b]! - far[a]!)
  s.things.set(rng.pick(away.slice(0, 5)), 'stairs')
  const put = (thing: Thing) => s.things.set(rng.pick(open().filter((cell) => far[cell]! > 2)), thing)
  for (let i = 0; i < 2 + rng.int(2); i++) put('gold')
  put('potion')
  if (floor % 3 === 0) put('potion')
  if (floor === 3 || floor === 7) put('sword')
  if (floor === 2 || floor === 5 || floor === 8) put('armour')
  let id = 0
  for (const kind of crowd(floor, rng)) {
    const at = rng.pick(open().filter((cell) => roomOf(cell) !== roomOf(s.at)))
    s.foes.push({ id: id++, kind, at, hp: KINDS[kind].hp, ready: rng.chance(0.5) })
  }
  look(s)
}

export function start(rng: Rng): State {
  const s: State = { floor: 1, walls: [], things: new Map(), foes: [], at: 0, hp: 10, max: 10, attack: 1, gold: 0, beaten: 0, seen: [], turns: 0, over: null }
  enter(s, 1, rng)
  return s
}

/** Shows the room the hero is in, with its walls. In a door it shows both sides. */
function look(s: State): void {
  const rooms = new Set<number>()
  if (inRoom(s.at)) rooms.add(roomOf(s.at))
  else for (const dir of STEPS) {
    const cell = next(s.at, dir)
    if (cell >= 0 && inRoom(cell)) rooms.add(roomOf(cell))
  }
  const grid = new Grid(COLS, ROWS, 0, 0, 1)
  for (let cell = 0; cell < CELLS; cell++) {
    if (!inRoom(cell) || !rooms.has(roomOf(cell))) continue
    for (let dx = -1; dx <= 1; dx++) for (let dy = -1; dy <= 1; dy++) {
      const x = (cell % COLS) + dx
      const y = Math.floor(cell / COLS) + dy
      if (x >= 0 && y >= 0 && x < COLS && y < ROWS) s.seen[grid.at(x + 0.5, y + 0.5)] = true
    }
  }
}

export const awake = (s: State, foe: Foe): boolean => s.seen[foe.at]!

/** One turn: the hero steps, strikes or waits (null), then everyone who has been seen moves. */
export function turn(s: State, dir: Step | null, rng: Rng): Event[] {
  if (s.over) return []
  const to = dir ? next(s.at, dir) : s.at
  if (to < 0 || s.walls[to]) return [{ kind: 'wall' }]
  const out: Event[] = []
  s.turns++
  const foe = s.foes.find((f) => f.at === to)
  if (foe) {
    foe.hp -= s.attack
    const dead = foe.hp <= 0
    out.push({ kind: 'strike', at: to, power: s.attack, dead })
    if (dead) {
      s.foes = s.foes.filter((f) => f !== foe)
      s.gold += KINDS[foe.kind].gold
      s.beaten++
    }
  } else if (dir) {
    s.at = to
    out.push({ kind: 'step' })
    look(s)
    const thing = s.things.get(to)
    // A potion stays where it is until it is of use.
    if (thing && thing !== 'stairs' && !(thing === 'potion' && s.hp === s.max)) {
      s.things.delete(to)
      if (thing === 'potion') s.hp = Math.min(s.max, s.hp + 5)
      if (thing === 'sword') s.attack++
      if (thing === 'armour') {
        s.max += 3
        s.hp += 3
      }
      if (thing === 'gold') s.gold += 3 + s.floor
      out.push({ kind: 'take', thing, at: to })
    }
    if (thing === 'stairs') {
      if (s.floor === FLOORS) {
        s.over = 'won'
        return [...out, { kind: 'won' }]
      }
      enter(s, s.floor + 1, rng)
      return [...out, { kind: 'stairs' }]
    }
  }

  const far = distances(s.walls, s.at)
  for (const f of s.foes) {
    if (!awake(s, f)) continue
    const slow = f.kind === 'slime' || f.kind === 'ogre'
    if (slow) {
      f.ready = !f.ready
      // It was getting ready; it acts on the turn after.
      if (f.ready) continue
    }
    const near = STEPS.map((d) => next(f.at, d)).filter((cell) => cell >= 0 && !s.walls[cell])
    if (near.includes(s.at)) {
      const power = KINDS[f.kind].hurt
      s.hp -= power
      out.push({ kind: 'hurt', from: f.at, power })
      if (s.hp <= 0) {
        s.over = 'lost'
        return [...out, { kind: 'lost' }]
      }
      continue
    }
    const free = near.filter((cell) => !s.foes.some((o) => o.at === cell))
    if (!free.length) continue
    if (f.kind === 'bat' && rng.chance(0.45)) f.at = rng.pick(free)
    else {
      // The shortest way; of two that are as short, the one that closes the wider gap.
      const cost = (cell: number) => far[cell]! * 100 + Math.max(Math.abs((cell % COLS) - (s.at % COLS)), Math.abs(Math.floor(cell / COLS) - Math.floor(s.at / COLS)))
      const best = free.reduce((a, b) => (cost(b) < cost(a) ? b : a))
      if (far[best]! < far[f.at]!) f.at = best
    }
  }
  return out
}

/** The first step on the way to a cell that has been seen, or null. */
export function towards(s: State, goal: number): Step | null {
  if (goal === s.at || !s.seen[goal] || s.walls[goal]) return null
  const far = distances(s.walls, goal, (cell) => !s.seen[cell] || (cell !== goal && s.foes.some((f) => f.at === cell)))
  let best: Step | null = null
  for (const dir of STEPS) {
    const cell = next(s.at, dir)
    if (cell >= 0 && far[cell]! >= 0 && (!best || far[cell]! < far[next(s.at, best)]!)) best = dir
  }
  return best
}
