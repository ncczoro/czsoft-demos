/**
 * Finds the 60 levels in levels.ts. Random car parks are solved in full, and one is kept for each step of difficulty.
 *   node src/games/let-me-out/make-levels.ts <seed> <seconds> > found.tsv
 */
import { Rng } from '../../engine/rng.ts'
import { EXIT, N, read, solve } from './rules.ts'

const [seed = '1', seconds = '40'] = process.argv.slice(2)
const rng = new Rng(Number(seed))
const end = Date.now() + Number(seconds) * 1000
while (Date.now() < end) {
  const cells = Array<string>(N * N).fill('.')
  const x = rng.int(3)
  cells[EXIT * N + x] = cells[EXIT * N + x + 1] = 'A'
  const wanted = 6 + rng.int(8)
  for (let n = 1, tries = 0; n < wanted && tries < 60; tries++) {
    const across = rng.chance(0.45)
    const length = rng.chance(0.7) ? 2 : 3
    const cx = rng.int(across ? N - length + 1 : N)
    const cy = rng.int(across ? N : N - length + 1)
    // A car lying across the exit row could never move out of the way.
    if (across && cy === EXIT) continue
    const at = Array.from({ length }, (_, i) => (cy + (across ? 0 : i)) * N + cx + (across ? i : 0))
    if (at.some((c) => cells[c] !== '.')) continue
    for (const c of at) cells[c] = String.fromCharCode(65 + n)
    n++
  }
  const map = cells.join('')
  const cars = read(map)
  const moves = solve(cars)
  if (moves && moves.length > 2) console.log(`${moves.length}\t${map}\t${cars.length}`)
}
