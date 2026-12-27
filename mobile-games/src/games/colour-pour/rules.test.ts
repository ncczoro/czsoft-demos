import assert from 'node:assert/strict'
import test from 'node:test'
import { colours, flow, make, pour, SIZE, solve, solved } from './rules.ts'
import { fact, span } from '../../shared/fact.ts'

test('the top run pours as far as it fits, and only onto its own colour', () => {
  const tubes = [[0, 1, 1], [2, 1], [2, 0, 0, 1], [1, 1, 1], []]
  assert.equal(flow(tubes, 0, 1), 2)
  assert.equal(flow(tubes, 1, 0), 1)
  assert.equal(flow(tubes, 0, 2), 0, 'a full tube takes nothing')
  assert.equal(flow(tubes, 3, 4), 0, 'moving a sorted tube into an empty one is no move')
  assert.equal(pour(tubes, 2, 3), 1)
  assert.deepEqual(tubes[3], [1, 1, 1, 1])
})

test('levels 1 to 60 are solvable: the solution found, played back, sorts every tube', () => {
  const pours: number[] = []
  for (let level = 1; level <= 60; level++) {
    const { tubes, par } = make(level)
    const units = tubes.flat()
    for (let c = 0; c < colours(level); c++) assert.equal(units.filter((u) => u === c).length, SIZE)
    const path = solve(tubes)!
    assert.equal(path.length, par)
    pours.push(par)
    for (const [a, b] of path) assert.ok(pour(tubes, a, b) > 0)
    assert.ok(solved(tubes), `level ${level}`)
  }
  fact(`60 levels solved, in ${span(pours)} pours`)
})

test('the solver says so when nothing can be done', () => {
  assert.equal(solve([[0, 1, 0, 1], [1, 0, 1, 0]]), null)
})
