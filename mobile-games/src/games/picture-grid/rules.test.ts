import assert from 'node:assert/strict'
import test from 'node:test'
import { PICTURES } from './pictures.ts'
import { clue, column, deduce, done, N, row, solve, target } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('clues count the filled runs of a line', () => {
  assert.deepEqual(clue([1, 1, 0, 1, 0, 0, 1, 1, 1, 0]), [2, 1, 3])
  assert.deepEqual(clue(Array(10).fill(0)), [0])
  fact(`${PICTURES.length} pictures, each solved line by line without a guess`)
})

test('a run longer than half the line fixes its middle', () => {
  assert.deepEqual(deduce([7], Array(10).fill(0)), [0, 0, 0, 1, 1, 1, 1, 0, 0, 0])
  assert.equal(deduce([7], [0, 0, 0, 0, 2, 0, 0, 0, 0, 0]), null)
})

for (const [i, picture] of PICTURES.entries()) {
  test(`${picture.en} can be solved line by line without guessing`, () => {
    const cells = target(i + 1)
    assert.equal(cells.length, N * N)
    const marks = solve(cells)
    const open = marks.flatMap((m, c) => (m ? [] : [`${Math.floor(c / N)},${c % N}`]))
    assert.deepEqual(open, [])
    assert.ok(done(cells, marks))
    for (let l = 0; l < N; l++) {
      assert.deepEqual(clue(row(marks, l)), clue(row(cells, l)))
      assert.deepEqual(clue(column(marks, l)), clue(column(cells, l)))
    }
  })
}
