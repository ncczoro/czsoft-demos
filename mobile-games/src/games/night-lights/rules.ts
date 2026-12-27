import { around } from '../../engine/grid.ts'
import { Rng } from '../../engine/rng.ts'

/** Lights are one bit each in a number, so the largest house is 5 × 6 windows. */
export interface State {
  cols: number
  rows: number
  lights: number
  presses: number
  par: number
}
export const size = (level: number): [number, number] => [[3, 3], [3, 4], [4, 4], [4, 5], [5, 5], [5, 6]][Math.min(5, Math.floor((level - 1) / 4))] as [number, number]

/** The windows one press changes: itself and its neighbours. */
export const reach = (cell: number, cols: number, rows: number): number => around(cell, cols, rows).reduce((bits, c) => bits | (1 << c), 1 << cell)

const ones = (n: number): number => {
  let count = 0
  for (; n; n &= n - 1) count++
  return count
}

/**
 * Solves the lights as equations in arithmetic modulo 2, by Gaussian elimination.
 * Pressing twice changes nothing and order does not matter, so an answer is a set of windows.
 * Some houses have presses that cancel out; trying all their combinations gives the shortest answer.
 */
export function solve(cols: number, rows: number, lights: number): number | null {
  const n = cols * rows
  // Each equation: which presses change this light (low bits), and is it on (kept apart).
  const eq = Array.from({ length: n }, (_, cell) => ({ bits: reach(cell, cols, rows), on: (lights >> cell) & 1 }))
  const pivots: number[] = []
  let row = 0
  for (let col = 0; col < n; col++) {
    const at = eq.findIndex((e, i) => i >= row && (e.bits >> col) & 1)
    if (at < 0) continue
    ;[eq[row], eq[at]] = [eq[at]!, eq[row]!]
    eq.forEach((e, i) => {
      if (i !== row && (e.bits >> col) & 1) {
        e.bits ^= eq[row]!.bits
        e.on ^= eq[row]!.on
      }
    })
    pivots.push(col)
    row++
  }
  if (eq.slice(row).some((e) => e.on)) return null
  const spare = Array.from({ length: n }, (_, i) => i).filter((c) => !pivots.includes(c))
  let best = -1
  for (let choice = 0; choice < 1 << spare.length; choice++) {
    const free = spare.reduce((bits, c, i) => bits | (((choice >> i) & 1) << c), 0)
    const answer = pivots.reduce((bits, c, i) => bits | ((eq[i]!.on ^ (ones(eq[i]!.bits & free) & 1)) << c), free)
    if (best < 0 || ones(answer) < ones(best)) best = answer
  }
  return best
}

export const press = (s: State, cell: number): void => {
  s.lights ^= reach(cell, s.cols, s.rows)
  s.presses++
}

/** Starts dark and presses windows at random, so every house can be put to sleep. Of 80 tries it keeps the hardest. */
export function make(level: number): State {
  const [cols, rows] = size(level)
  const wanted = Math.min(3 + ((level - 1) % 4) + Math.floor(level / 3), 12)
  let best: State | undefined
  for (let n = 0; n < 80; n++) {
    const rng = new Rng(level * 97 + n)
    const s: State = { cols, rows, lights: 0, presses: 0, par: 0 }
    for (const cell of rng.shuffle(Array.from({ length: cols * rows }, (_, i) => i)).slice(0, wanted)) press(s, cell)
    if (!s.lights) continue
    s.par = ones(solve(cols, rows, s.lights)!)
    s.presses = 0
    if (s.par >= wanted) return s
    if (!best || s.par > best.par) best = s
  }
  return best!
}
