import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { match } from '../../shared/match.ts'
import { rules, sow, start, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

const board = (houses: number[], turn: 0 | 1 = 0): State => ({ houses, store: [0, 0], turn, quiet: 0 })

test('no seed is ever lost, and every game ends', () => {
  const rng = new Rng(3)
  for (let g = 0; g < 400; g++) {
    let s = start()
    let n = 0
    while (rules.winner(s) === null) {
      s = rules.play(s, rng.pick(rules.moves(s)))
      assert.equal(s.houses.reduce((a, b) => a + b, 0) + s.store[0] + s.store[1], 48)
      assert.ok(++n < 1000)
    }
  }
})

test('two and three are taken, also in the houses before, but only on the other side', () => {
  const s = board([0, 0, 0, 0, 0, 3, 1, 2, 1, 5, 0, 0])
  assert.deepEqual(sow(s, 5).taken, [8, 7, 6])
  const next = rules.play(s, 5)
  assert.deepEqual(next.store, [7, 0])
  assert.deepEqual(sow(board([1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9]), 0).taken, [], 'nothing is taken on the own side')
})

test('twelve seeds skip the house they came from', () => {
  const { houses, path } = sow(board([0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0]), 2)
  assert.equal(houses[2], 0)
  assert.equal(path.length, 12)
  assert.equal(path.at(-1), 3)
})

test('taking everything is not allowed, and a side with nothing must be fed', () => {
  assert.deepEqual(sow(board([0, 0, 0, 0, 0, 2, 1, 1, 0, 0, 0, 0]), 5).taken, [])
  assert.deepEqual(rules.moves(board([3, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0])), [5])
})

test('hard beats easy', () => {
  const { points, slowest } = match(rules, start, 9000, 60, 20, 0.25)
  fact(`hard against easy: ${points * 100}% of the points, slowest move ${slowest.toFixed(0)} ms`)
  assert.ok(points >= 0.8, `${points}`)
})
