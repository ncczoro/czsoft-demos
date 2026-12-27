import { PICTURES } from './pictures.ts'

export const N = 10
/** 0 unknown, 1 filled, 2 crossed out. */
export type Mark = 0 | 1 | 2

export const target = (level: number): number[] => [...PICTURES[(level - 1) % PICTURES.length]!.rows.replaceAll(' ', '')].map((c) => (c === '#' ? 1 : 0))
export const row = (cells: readonly number[], y: number): number[] => cells.slice(y * N, y * N + N)
export const column = (cells: readonly number[], x: number): number[] => Array.from({ length: N }, (_, y) => cells[y * N + x]!)

/** The clue of a line: the lengths of its filled runs. An empty line has the clue 0. */
export function clue(line: readonly number[]): number[] {
  const runs = line.map((v) => (v === 1 ? '#' : ' ')).join('').split(' ').filter(Boolean).map((run) => run.length)
  return runs.length ? runs : [0]
}

/** Every way to lay a clue in a line that agrees with what is known; keeps only what all of them share. */
export function deduce(runs: readonly number[], known: readonly Mark[]): Mark[] | null {
  const blocks = runs[0] ? runs : []
  const sum: number[] = Array<number>(N).fill(0)
  let ways = 0
  const line: number[] = Array<number>(N).fill(0)
  const lay = (block: number, from: number): void => {
    if (block === blocks.length) {
      for (let i = from; i < N; i++) if (known[i] === 1) return
      ways++
      line.forEach((v, i) => (sum[i]! += v))
      return
    }
    const length = blocks[block]!
    for (let at = from; at + length <= N; at++) {
      let fits = at + length === N || known[at + length] !== 1
      for (let i = at; i < at + length; i++) if (known[i] === 2) fits = false
      if (fits) {
        for (let i = at; i < at + length; i++) line[i] = 1
        lay(block + 1, at + length + 1)
        for (let i = at; i < at + length; i++) line[i] = 0
      }
      // A filled cell cannot be left behind.
      if (known[at] === 1) break
    }
  }
  lay(0, 0)
  return ways ? sum.map((n) => (n === ways ? 1 : n === 0 ? 2 : 0)) : null
}

/** Solves by looking at one line at a time, as a person does: no guessing. Unknown cells stay 0. */
export function solve(cells: readonly number[], start: readonly Mark[] = []): Mark[] {
  const known: Mark[] = Array.from({ length: N * N }, (_, i) => start[i] ?? 0)
  const lines = Array.from({ length: N }, (_, i) => i)
  const rows = lines.map((y) => clue(row(cells, y)))
  const cols = lines.map((x) => clue(column(cells, x)))
  for (let changed = true; changed; ) {
    changed = false
    const learn = (i: number, mark: Mark) => {
      if (mark && !known[i]) {
        known[i] = mark
        changed = true
      }
    }
    for (const y of lines) deduce(rows[y]!, row(known, y) as Mark[])?.forEach((m, x) => learn(y * N + x, m))
    for (const x of lines) deduce(cols[x]!, column(known, x) as Mark[])?.forEach((m, y) => learn(y * N + x, m))
  }
  return known
}

export const done = (cells: readonly number[], marks: readonly Mark[]): boolean => cells.every((v, i) => (v === 1) === (marks[i] === 1))
