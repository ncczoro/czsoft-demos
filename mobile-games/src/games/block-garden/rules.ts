import type { Rng } from '../../engine/rng.ts'

/** The board is N × N. A cell holds a colour number, or -1 when empty. */
export const N = 8

export interface Piece {
  cells: readonly (readonly [x: number, y: number])[]
  w: number
  h: number
  hue: number
}

export interface State {
  board: number[]
  hand: (Piece | null)[]
  score: number
  /** Placements in a row that cleared something. */
  streak: number
  lines: number
}

/** Rows of a shape separated by `/`; `#` is a filled cell. Each turn of a shape is listed on its own. */
const SHAPES = [
  '#', '##', '#/#', '###', '#/#/#', '####', '#/#/#/#', '#####', '#/#/#/#/#',
  '##/##', '###/###', '##/##/##', '###/###/###',
  '#./##', '.#/##', '##/#.', '##/.#',
  '#../###', '..#/###', '###/#..', '###/..#', '##/#./#.', '##/.#/.#', '#./#./##', '.#/.#/##',
  '#../#../###', '..#/..#/###', '###/#../#..', '###/..#/..#',
  '.#./###', '###/.#.', '#./##/#.', '.#/##/.#',
  '.##/##.', '##./.##', '#./##/.#', '.#/##/#.',
].map((text) => {
  const rows = text.split('/')
  const cells = rows.flatMap((row, y) => [...row].flatMap((c, x) => (c === '#' ? [[x, y] as const] : [])))
  return { cells, w: rows[0]!.length, h: rows.length }
})
/** Used when the board is nearly full. */
const SMALL = SHAPES.filter((s) => s.cells.length <= 3)

export function fits(board: readonly number[], piece: Pick<Piece, 'cells' | 'w' | 'h'>, x: number, y: number): boolean {
  if (x < 0 || y < 0 || x + piece.w > N || y + piece.h > N) return false
  return piece.cells.every(([cx, cy]) => board[(y + cy) * N + x + cx] === -1)
}

/** Every full row and column, as lists of cells. */
export function fullLines(board: readonly number[]): number[][] {
  const lines: number[][] = []
  for (let i = 0; i < N; i++) {
    const row = Array.from({ length: N }, (_, k) => i * N + k)
    const column = Array.from({ length: N }, (_, k) => k * N + i)
    for (const line of [row, column]) if (line.every((cell) => board[cell]! >= 0)) lines.push(line)
  }
  return lines
}

/** The board after a placement, with full lines removed. */
export function after(board: readonly number[], piece: Piece | Omit<Piece, 'hue'>, x: number, y: number): number[] {
  const next = [...board]
  for (const [cx, cy] of piece.cells) next[(y + cy) * N + x + cx] = 0
  for (const line of fullLines(next)) for (const cell of line) next[cell] = -1
  return next
}

export function anywhere(board: readonly number[], piece: Omit<Piece, 'hue'>): boolean {
  for (let y = 0; y + piece.h <= N; y++) for (let x = 0; x + piece.w <= N; x++) if (fits(board, piece, x, y)) return true
  return false
}

/** Can all the pieces be placed, in some order, counting the lines cleared on the way? */
export function placeable(board: readonly number[], pieces: readonly Omit<Piece, 'hue'>[], budget = { left: 4000 }): boolean {
  if (!pieces.length) return true
  for (let i = 0; i < pieces.length; i++) {
    const piece = pieces[i]!
    const others = pieces.filter((_, k) => k !== i)
    for (let y = 0; y + piece.h <= N; y++) {
      for (let x = 0; x + piece.w <= N; x++) {
        if (!fits(board, piece, x, y)) continue
        if (budget.left-- < 0) return false
        if (placeable(after(board, piece, x, y), others, budget)) return true
      }
    }
  }
  return false
}

/** Three pieces that can all be placed. The board always has room for at least one line-clearing set of small ones. */
export function deal(board: readonly number[], rng: Rng): Piece[] {
  for (let tries = 0; tries < 60; tries++) {
    const from = tries < 40 ? SHAPES : SMALL
    const hand = [0, 1, 2].map(() => ({ ...rng.pick(from), hue: rng.int(7) }))
    if (placeable(board, hand)) return hand
  }
  return [0, 1, 2].map(() => ({ ...SHAPES[0]!, hue: rng.int(7) }))
}

export function start(rng: Rng): State {
  const board = Array<number>(N * N).fill(-1)
  return { board, hand: deal(board, rng), score: 0, streak: 0, lines: 0 }
}

/** Places a piece from the hand. Returns the cleared lines and points, or null when it does not fit. */
export function place(s: State, index: number, x: number, y: number, rng: Rng): { cleared: number[][]; gained: number } | null {
  const piece = s.hand[index]
  if (!piece || !fits(s.board, piece, x, y)) return null
  for (const [cx, cy] of piece.cells) s.board[(y + cy) * N + x + cx] = piece.hue
  const cleared = fullLines(s.board)
  for (const line of cleared) for (const cell of line) s.board[cell] = -1
  s.streak = cleared.length ? s.streak + 1 : 0
  s.lines += cleared.length
  // Two lines at once are worth more than two single lines, and a streak more again.
  const gained = piece.cells.length + cleared.length ** 2 * 10 * Math.max(1, s.streak)
  s.score += gained
  s.hand[index] = null
  if (s.hand.every((p) => !p)) s.hand = deal(s.board, rng)
  return { cleared, gained }
}

export const stuck = (s: State): boolean => !s.hand.some((piece) => piece && anywhere(s.board, piece))
