import type { Dir } from '../../engine/index.ts'
import type { Rng } from '../../engine/rng.ts'

export const COLS = 14
export const ROWS = 21
const STEP: Record<Dir, number> = { left: -1, right: 1, up: -COLS, down: COLS }
const BACK: Record<Dir, Dir> = { left: 'right', right: 'left', up: 'down', down: 'up' }

export interface State {
  /** Cells from head to tail. */
  body: number[]
  dir: Dir
  /** Turns waiting: two quick swipes both count. */
  turns: Dir[]
  food: number
  /** A flower worth more, for a short while. */
  bonus: { cell: number; left: number } | null
  grow: number
  score: number
  eaten: number
  /** With open edges the caterpillar comes back on the other side. */
  open: boolean
  over: boolean
}

/** Any cell that is free, or -1 when the garden is full. */
function free(s: State, rng: Rng): number {
  const cells: number[] = []
  for (let i = 0; i < COLS * ROWS; i++) if (!s.body.includes(i) && i !== s.food && i !== s.bonus?.cell) cells.push(i)
  return cells.length ? rng.pick(cells) : -1
}

export function start(open: boolean, rng: Rng): State {
  const head = 10 * COLS + 6
  const s: State = { body: [head, head - 1, head - 2, head - 3], dir: 'right', turns: [], food: -1, bonus: null, grow: 0, score: 0, eaten: 0, open, over: false }
  s.food = free(s, rng)
  return s
}

export function turn(s: State, dir: Dir): void {
  const last = s.turns.at(-1) ?? s.dir
  if (dir !== last && dir !== BACK[last] && s.turns.length < 2) s.turns.push(dir)
}

/** The cell one step ahead, or -1 for the fence. */
export function ahead(s: State, dir: Dir): number {
  const head = s.body[0]!
  const x = head % COLS
  const y = Math.floor(head / COLS)
  if ((dir === 'left' && x === 0) || (dir === 'right' && x === COLS - 1)) return s.open ? head + (x ? 1 - COLS : COLS - 1) : -1
  if ((dir === 'up' && y === 0) || (dir === 'down' && y === ROWS - 1)) return s.open ? (y ? x : (ROWS - 1) * COLS + x) : -1
  return head + STEP[dir]
}

/** Moves one cell. Returns what was eaten. */
export function step(s: State, rng: Rng): 'food' | 'bonus' | null {
  s.dir = s.turns.shift() ?? s.dir
  const next = ahead(s, s.dir)
  // The tail moves on in the same step, so its cell is free, unless the caterpillar is growing.
  const body = s.grow ? s.body : s.body.slice(0, -1)
  if (next < 0 || body.includes(next)) {
    s.over = true
    return null
  }
  s.body.unshift(next)
  if (s.grow) s.grow--
  else s.body.pop()
  if (s.bonus && --s.bonus.left <= 0) s.bonus = null
  if (next === s.food) {
    s.eaten++
    s.score += 10
    s.grow += 2
    s.food = -1
    s.food = free(s, rng)
    if (s.eaten % 5 === 0) s.bonus = { cell: free(s, rng), left: 45 }
    return 'food'
  }
  if (next === s.bonus?.cell) {
    s.score += 10 + s.bonus.left
    s.bonus = null
    return 'bonus'
  }
  return null
}

/** Seconds between steps: faster with every leaf, up to a limit. */
export const pace = (s: State): number => Math.max(0.078, 0.165 - s.eaten * 0.0028)
