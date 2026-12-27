import assert from 'node:assert/strict'
import test from 'node:test'
import { LEVELS } from './levels.ts'
import { free, load, move, reach, read, solve } from './rules.ts'
import { fact, span } from '../../shared/fact.ts'

test('every level is solved again from scratch: the way out exists and is exactly as long as stated', () => {
  assert.equal(LEVELS.length, 60)
  assert.equal(new Set(LEVELS.map(([, map]) => map)).size, 60)
  LEVELS.forEach(([par], i) => {
    let { cars } = load(i + 1)
    const path = solve(cars)!
    assert.equal(path.length, par, `level ${i + 1}`)
    for (const step of path) {
      const [a, b] = reach(cars, step[0])
      assert.ok(step[1] >= a && step[1] <= b && step[1] !== 0)
      cars = move(cars, step)
    }
    assert.ok(free(cars))
  })
  fact(`60 levels solved again from scratch, the shortest way out is ${span(LEVELS.map(([par]) => par))} moves`)
})

test('levels never get easier', () => {
  for (let i = 1; i < LEVELS.length; i++) assert.ok(LEVELS[i]![0] >= LEVELS[i - 1]![0])
})

test('cars slide only along their own length and stop at others', () => {
  const cars = read('B.....B.....AA..C...CC...D.....D.....'.slice(0, 36))
  assert.deepEqual(reach(cars, 0), [0, 2])
})
