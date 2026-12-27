import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { match } from '../../shared/match.ts'
import { think } from '../../shared/search.ts'
import { COLS, LINES, ROWS, rules, set as board, start } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('there are 188 runs of five on a 9 by 11 board', () => {
  assert.equal(LINES.length, 5 * 11 + 9 * 7 + 5 * 7 * 2)
  assert.ok(LINES.every((l) => new Set(l).size === 5 && l.every((c) => c >= 0 && c < COLS * ROWS)))
})

const set = (zero: number[], one: number[], turn: 0 | 1) => board(start().at.map((_, i) => (zero.includes(i) ? 0 : one.includes(i) ? 1 : -1)), turn)
const row = (y: number, ...xs: number[]) => xs.map((x) => y * COLS + x)

test('five in a row wins in every direction', () => {
  for (const line of LINES) {
    const s = rules.play(set(line.slice(0, 4), [], 0), line[4]!)
    assert.equal(rules.winner(s), 0)
  }
})

test('the running counts always match the board', () => {
  const rng = new Rng(8)
  for (let g = 0; g < 40; g++) {
    let s = start()
    while (rules.winner(s) === null) {
      s = rules.play(s, rng.pick(s.at.flatMap((p, i) => (p === -1 ? [i] : []))))
      assert.deepEqual(s.runs, board(s.at, s.turn).runs)
    }
  }
})

test('the computer finishes a four and stops one', () => {
  const rng = new Rng(1)
  assert.ok([row(5, 1)[0], row(5, 6)[0]].includes(think(rules, set(row(5, 2, 3, 4, 5), row(8, 1, 2, 3), 0), 3000, rng)))
  assert.equal(think(rules, set([...row(5, 2, 3, 4, 5), ...row(1, 7)], row(5, 1), 1), 3000, rng), row(5, 6)[0])
  // An open three must be stopped at one of its ends, or it becomes an open four.
  assert.ok([row(5, 2)[0], row(5, 6)[0], row(5, 1)[0], row(5, 7)[0]].includes(think(rules, set(row(5, 3, 4, 5), row(8, 1, 7), 1), 3000, rng)))
})

test('hard beats easy', () => {
  const { points, slowest } = match(rules, start, 2600, 12, 14, 0.25)
  fact(`hard against easy: ${(points * 100).toFixed(0)}% of the points, slowest move ${slowest.toFixed(0)} ms`)
  assert.ok(points >= 0.8, `${points}`)
})
