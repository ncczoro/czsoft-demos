import { Rng } from '../../engine/rng.ts'

export const COLS = 7
export const ROWS = 8
export const SIZE = COLS * ROWS

/** What a gem does as it goes: nothing, clear its row, its column, or the 3 × 3 around it. */
export type Power = 0 | 1 | 2 | 3
export interface Gem {
  kind: number
  power: Power
}
export type Board = (Gem | null)[]

export interface State {
  board: Board
  goals: { kind: number; left: number }[]
  moves: number
  kinds: number
  score: number
}

const same = (a: Gem | null | undefined, b: Gem | null | undefined) => !!a && !!b && a.kind === b.kind

/** Every straight run of three or more, as lists of cells. */
export function runs(board: Board): { cells: number[]; across: boolean }[] {
  const out: { cells: number[]; across: boolean }[] = []
  const scan = (lines: number, length: number, cell: (line: number, i: number) => number, across: boolean) => {
    for (let line = 0; line < lines; line++) {
      let from = 0
      for (let i = 1; i <= length; i++) {
        if (i < length && same(board[cell(line, i)], board[cell(line, from)])) continue
        if (i - from >= 3 && board[cell(line, from)]) out.push({ cells: Array.from({ length: i - from }, (_, k) => cell(line, from + k)), across })
        from = i
      }
    }
  }
  scan(ROWS, COLS, (row, i) => row * COLS + i, true)
  scan(COLS, ROWS, (col, i) => i * COLS + col, false)
  return out
}

/** Clears all runs, sets off the powers they touch, and leaves a power gem for a run of four, five or a corner. */
export function clear(board: Board, moved: readonly number[] = []): { cleared: number[]; made: number[] } | null {
  const found = runs(board)
  if (!found.length) return null
  const times = new Map<number, number>()
  for (const { cells } of found) for (const cell of cells) times.set(cell, (times.get(cell) ?? 0) + 1)
  const made = new Map<number, Gem>()
  for (const { cells, across } of found) {
    const kind = board[cells[0]!]!.kind
    const corner = cells.find((cell) => times.get(cell)! > 1)
    const at = corner ?? cells.find((cell) => moved.includes(cell)) ?? cells[cells.length >> 1]!
    if (corner !== undefined || cells.length >= 5) made.set(at, { kind, power: 3 })
    else if (cells.length === 4) made.set(at, { kind, power: across ? 2 : 1 })
  }
  const cleared = new Set(times.keys())
  // A set grows while it is walked, so powers set each other off.
  for (const cell of cleared) {
    const power = board[cell]?.power
    const x = cell % COLS
    const y = Math.floor(cell / COLS)
    if (power === 1) for (let i = 0; i < COLS; i++) cleared.add(y * COLS + i)
    if (power === 2) for (let i = 0; i < ROWS; i++) cleared.add(i * COLS + x)
    if (power === 3) {
      for (let dy = -1; dy <= 1; dy++) {
        for (let dx = -1; dx <= 1; dx++) {
          if (x + dx >= 0 && x + dx < COLS && y + dy >= 0 && y + dy < ROWS) cleared.add((y + dy) * COLS + x + dx)
        }
      }
    }
  }
  return { cleared: [...cleared], made: [...made].map(([cell, gem]) => ((board[cell] = gem), cell)) }
}

/** Removes the cleared gems (made ones stay), counts them towards the goals and scores them. */
export function collect(s: State, hit: { cleared: number[]; made: number[] }, before: Board, chain: number): number {
  for (const cell of hit.cleared) {
    const goal = s.goals.find((g) => g.kind === before[cell]?.kind)
    if (goal) goal.left = Math.max(0, goal.left - 1)
    if (!hit.made.includes(cell)) s.board[cell] = null
  }
  const gained = hit.cleared.length * 10 * chain
  s.score += gained
  return gained
}

/** Lets gems fall into the gaps and new ones drop in from above. Returns how many rows each one fell. */
export function fall(s: State, rng: Rng): Map<Gem, number> {
  const rows = new Map<Gem, number>()
  for (let x = 0; x < COLS; x++) {
    let gap = 0
    for (let y = ROWS - 1; y >= 0; y--) {
      const gem = s.board[y * COLS + x]
      if (!gem) gap++
      else if (gap) {
        s.board[(y + gap) * COLS + x] = gem
        s.board[y * COLS + x] = null
        rows.set(gem, gap)
      }
    }
    for (let y = 0; y < gap; y++) {
      const gem: Gem = { kind: rng.int(s.kinds), power: 0 }
      s.board[y * COLS + x] = gem
      rows.set(gem, gap)
    }
  }
  return rows
}

export function swap(board: Board, a: number, b: number): void {
  const gem = board[a]!
  board[a] = board[b]!
  board[b] = gem
}
export const adjacent = (a: number, b: number): boolean =>
  Math.abs((a % COLS) - (b % COLS)) + Math.abs(Math.floor(a / COLS) - Math.floor(b / COLS)) === 1

/** Every swap that makes a run. */
export function swaps(board: Board): [number, number][] {
  const out: [number, number][] = []
  for (let a = 0; a < SIZE; a++) {
    for (const b of [a + 1, a + COLS]) {
      if (b >= SIZE || !adjacent(a, b)) continue
      swap(board, a, b)
      if (runs(board).length) out.push([a, b])
      swap(board, a, b)
    }
  }
  return out
}

/** Mixes the board until nothing is matched yet and a move exists. */
export function mix(s: State, rng: Rng): void {
  do rng.shuffle(s.board)
  while (runs(s.board).length || !swaps(s.board).length)
}

export function start(level: number): State {
  const rng = new Rng(level * 31)
  const kinds = level < 3 ? 5 : 6
  const goals = rng
    .shuffle(Array.from({ length: kinds }, (_, i) => i))
    .slice(0, level < 4 ? 2 : 3)
    .map((kind) => ({ kind, left: Math.min(10 + level, level < 4 ? 18 : 20) }))
  const s: State = { board: Array.from({ length: SIZE }, () => ({ kind: rng.int(kinds), power: 0 as Power })), goals, moves: level < 4 ? 18 : 28, kinds, score: 0 }
  mix(s, rng)
  return s
}
