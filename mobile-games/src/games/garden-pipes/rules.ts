import { around } from '../../engine/grid.ts'
import { Rng } from '../../engine/rng.ts'

/** A pipe is the set of sides it opens on: up 1, right 2, down 4, left 8. */
export interface State {
  cols: number
  rows: number
  pipes: number[]
  /** Quarter turns made so far. */
  turns: number
  par: number
  tap: number
}
export const SIDES = [1, 2, 4, 8] as const

export const turn = (pipe: number, times = 1): number => {
  for (let i = 0; i < times; i++) pipe = ((pipe << 1) & 15) | (pipe >> 3)
  return pipe
}
export const size = (level: number): [number, number] => {
  const cols = Math.min(4 + Math.floor(level / 3), 8)
  return [cols, Math.min(cols + 1 + Math.floor(level / 5), 10)]
}

const side = (from: number, to: number, cols: number) => (to === from - cols ? 1 : to === from + 1 ? 2 : to === from + cols ? 4 : 8)

/** The cells water reaches from the tap: both pipes must open towards each other. */
export function wet(s: State): Set<number> {
  const seen = new Set([s.tap])
  for (const cell of seen) {
    for (const next of around(cell, s.cols, s.rows)) {
      if (s.pipes[cell]! & side(cell, next, s.cols) && s.pipes[next]! & side(next, cell, s.cols)) seen.add(next)
    }
  }
  return seen
}
export const done = (s: State): boolean => wet(s).size === s.pipes.length

/** The fewest quarter turns from one position of a pipe to another. */
function between(from: number, to: number): number {
  let n = 0
  while (turn(from, n) !== to) n++
  return n
}

/** Grows a tree of pipes over the whole garden, then turns every piece at random. */
export function make(level: number): State & { answer: number[] } {
  const rng = new Rng(level * 53)
  const [cols, rows] = size(level)
  const answer = new Array<number>(cols * rows).fill(0)
  const tap = Math.floor(rows / 2) * cols + (cols >> 1)
  const grown = [tap]
  while (grown.length < cols * rows) {
    // Mostly from the newest cell, which gives long winding pipes with some branches.
    const from = rng.chance(0.65) ? grown.at(-1)! : rng.pick(grown)
    const open = around(from, cols, rows).filter((c) => !answer[c] && c !== tap)
    const branches = SIDES.filter((bit) => answer[from]! & bit).length
    if (!open.length || branches > 2) {
      const other = rng.pick(grown)
      grown.splice(grown.indexOf(other), 1)
      grown.push(other)
      if (around(other, cols, rows).every((c) => answer[c] || c === tap) || branches > 3) continue
    }
    const at = open.length && branches <= 2 ? from : grown.at(-1)!
    const next = around(at, cols, rows).filter((c) => !answer[c] && c !== tap)
    if (!next.length) continue
    const to = rng.pick(next)
    answer[at] = answer[at]! | side(at, to, cols)
    answer[to] = answer[to]! | side(to, at, cols)
    grown.push(to)
  }
  const pipes = answer.map((pipe) => turn(pipe, rng.int(4)))
  const s = { cols, rows, pipes, turns: 0, par: 0, tap, answer }
  if (done(s)) pipes[0] = turn(pipes[0]!)
  s.par = pipes.reduce((sum, pipe, i) => sum + between(pipe, answer[i]!), 0)
  return s
}
