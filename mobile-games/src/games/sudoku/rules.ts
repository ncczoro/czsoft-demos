import type { Rng } from '../../engine/rng.ts'

export const box = (i: number): number => Math.floor(i / 27) * 3 + Math.floor((i % 9) / 3)
export const sees = (a: number, b: number): boolean =>
  a !== b && (a % 9 === b % 9 || Math.floor(a / 9) === Math.floor(b / 9) || box(a) === box(b))

/**
 * Finds up to `most` solutions. It always tries the cell with the fewest choices next, which keeps the search tiny.
 * `order` shuffles the digits, so an empty grid gives a random full one.
 */
export function solve(start: readonly number[], most = 2, order: readonly number[] = [1, 2, 3, 4, 5, 6, 7, 8, 9]): number[][] {
  const cells = [...start]
  // One bit for each digit used in every row, column and box.
  const rows = new Uint16Array(9)
  const cols = new Uint16Array(9)
  const boxes = new Uint16Array(9)
  const flip = (i: number, digit: number) => {
    const bit = 1 << digit
    rows[Math.floor(i / 9)]! ^= bit
    cols[i % 9]! ^= bit
    boxes[box(i)]! ^= bit
  }
  const used = (i: number) => rows[Math.floor(i / 9)]! | cols[i % 9]! | boxes[box(i)]!
  for (let i = 0; i < 81; i++) {
    const digit = cells[i]!
    if (!digit) continue
    if (used(i) & (1 << digit)) return []
    flip(i, digit)
  }
  const found: number[][] = []
  const search = (): void => {
    let at = -1
    let fewest = 10
    for (let i = 0; i < 81 && fewest > 1; i++) {
      if (cells[i]) continue
      const taken = used(i)
      let n = 0
      for (let d = 1; d <= 9; d++) if (!(taken & (1 << d))) n++
      if (n < fewest) {
        fewest = n
        at = i
      }
    }
    if (at < 0) return void found.push([...cells])
    const taken = used(at)
    for (const digit of order) {
      if (taken & (1 << digit)) continue
      cells[at] = digit
      flip(at, digit)
      search()
      flip(at, digit)
      cells[at] = 0
      if (found.length >= most) return
    }
  }
  search()
  return found
}

/** How many numbers are given at each difficulty. */
export const GIVEN = [42, 34, 27]

export interface State {
  cells: number[]
  given: boolean[]
  answer: number[]
  /** Pencil marks: one bit for each digit. */
  notes: number[]
  mistakes: number
}

/** Removes numbers from a full grid in pairs, as long as only one solution is left. */
export function make(difficulty: number, rng: Rng): State {
  const target = GIVEN[difficulty]!
  for (;;) {
    const answer = solve(Array<number>(81).fill(0), 1, rng.shuffle([1, 2, 3, 4, 5, 6, 7, 8, 9]))[0]!
    // The search fills an empty grid in a fixed pattern; swapping whole rows and columns inside their bands hides it.
    const band = () => rng.shuffle([0, 1, 2]).flatMap((b) => rng.shuffle([0, 1, 2]).map((r) => b * 3 + r))
    const [rows, cols] = [band(), band()]
    const full = answer.map((_, i) => answer[rows[Math.floor(i / 9)]! * 9 + cols[i % 9]!]!)
    const cells = [...full]
    let left = 81
    for (const i of rng.shuffle(Array.from({ length: 41 }, (_, n) => n))) {
      if (left <= target) break
      const pair = [...new Set([i, 80 - i])]
      const kept = pair.map((c) => cells[c]!)
      for (const c of pair) cells[c] = 0
      if (solve(cells).length === 1) left -= pair.length
      else pair.forEach((c, n) => (cells[c] = kept[n]!))
    }
    // Some grids cannot be thinned this far: start again.
    if (left > target + 1) continue
    return { cells, given: cells.map(Boolean), answer: full, notes: Array<number>(81).fill(0), mistakes: 0 }
  }
}

/** Writes a digit. A right one also rubs out that note in the cells it sees. */
export function write(s: State, i: number, digit: number): boolean {
  if (s.given[i] || s.cells[i] === s.answer[i]) return true
  s.cells[i] = digit
  s.notes[i] = 0
  if (digit && digit !== s.answer[i]) return s.mistakes++, false
  for (let c = 0; c < 81; c++) if (sees(i, c)) s.notes[c]! &= ~(1 << digit)
  return true
}
export const done = (s: State): boolean => s.cells.every((d, i) => d === s.answer[i])
