import type { Rules } from '../../shared/search.ts'

/** Taller than wide, so the squares are big enough for a thumb. */
export const COLS = 9
export const ROWS = 11
const CELLS = COLS * ROWS

export interface State {
  at: (0 | 1 | -1)[]
  turn: 0 | 1
  last: number
  count: number
  /** The five that won. */
  five: number[] | null
  /** Stones of each side in every run of five, kept up to date so nothing has to be counted twice. */
  runs: [Uint8Array, Uint8Array]
}

/** Every run of five squares on the board. */
export const LINES: number[][] = []
for (let y = 0; y < ROWS; y++) for (let x = 0; x < COLS; x++) for (const [dx, dy] of [[1, 0], [0, 1], [1, 1], [-1, 1]] as const) {
  if (x + dx * 4 < 0 || x + dx * 4 >= COLS || y + dy * 4 >= ROWS) continue
  LINES.push([0, 1, 2, 3, 4].map((k) => (y + dy * k) * COLS + x + dx * k))
}
/** For each square, the numbers of the runs it is part of. */
const THROUGH: number[][] = Array.from({ length: CELLS }, (_, cell) => LINES.flatMap((line, i) => (line.includes(cell) ? [i] : [])))

/** A position with these stones on the board. */
export function set(at: State['at'], turn: 0 | 1): State {
  const runs = ([0, 1] as const).map((side) => Uint8Array.from(LINES, (line) => line.filter((c) => at[c] === side).length)) as State['runs']
  return { at, turn, last: -1, count: at.filter((p) => p !== -1).length, five: null, runs }
}
export const start = (): State => set(Array(CELLS).fill(-1), 0)
const NEAR: number[][] = Array.from({ length: CELLS }, (_, cell) => {
  const x = cell % COLS
  const y = Math.floor(cell / COLS)
  const out: number[] = []
  for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) if ((dx || dy) && x + dx >= 0 && x + dx < COLS && y + dy >= 0 && y + dy < ROWS) out.push(cell + dy * COLS + dx)
  return out
})
/** What a run of five is worth with 0 to 4 stones of one side and none of the other. */
const WORTH = [0, 1, 8, 60, 420]

export const rules: Rules<State, number> = {
  turn: (s) => s.turn,
  moves(s) {
    if (!s.count) return [Math.floor(CELLS / 2)]
    const other = s.turn ? 0 : 1
    const heat: { cell: number; h: number }[] = []
    for (let cell = 0; cell < CELLS; cell++) {
      if (s.at[cell] !== -1 || !NEAR[cell]!.some((n) => s.at[n] !== -1)) continue
      let h = 0
      for (const line of THROUGH[cell]!) {
        const own = s.runs[s.turn][line]!
        const their = s.runs[other][line]!
        if (!their) h += [1, 6, 40, 400, 100_000][own]!
        else if (!own) h += [1, 5, 32, 320, 20_000][their]!
      }
      heat.push({ cell, h })
    }
    heat.sort((a, b) => b.h - a.h)
    // Winning now, or stopping four, leaves nothing else to think about.
    if (heat[0] && heat[0].h >= 20_000) return [heat[0].cell]
    return heat.slice(0, 9).map(({ cell }) => cell)
  },
  play(s, cell) {
    const at = [...s.at]
    at[cell] = s.turn
    const own = s.runs[s.turn].slice()
    for (const line of THROUGH[cell]!) own[line]!++
    const five = THROUGH[cell]!.find((line) => own[line] === 5)
    return { at, turn: s.turn ? 0 : 1, last: cell, count: s.count + 1, five: five === undefined ? null : LINES[five]!, runs: s.turn ? [s.runs[0], own] : [own, s.runs[1]] }
  },
  winner(s) {
    if (s.five) return s.turn ? 0 : 1
    return s.count === CELLS ? 2 : null
  },
  value(s) {
    let v = 0
    const [red, blue] = s.runs
    for (let i = 0; i < LINES.length; i++) {
      // The side to move is half a step ahead.
      if (!blue[i]) v += WORTH[red[i]!]! * (s.turn ? 1 : 1.6)
      else if (!red[i]) v -= WORTH[blue[i]!]! * (s.turn ? 1.6 : 1)
    }
    return v
  },
}
/** Every free square: people may play where the search does not look. */
export const free = (s: State, cell: number): boolean => cell >= 0 && s.at[cell] === -1 && !s.five
