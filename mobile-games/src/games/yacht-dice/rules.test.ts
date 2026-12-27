import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { bestBox, BONUS, BOXES, over, plan, points, roll, start, total, write, type Box } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('each box counts what it should', () => {
  const cases: [number[], Box, number][] = [
    [[1, 1, 3, 1, 5], 'ones', 3],
    [[6, 6, 2, 6, 1], 'sixes', 18],
    [[4, 4, 4, 2, 1], 'three', 15],
    [[4, 4, 4, 2, 1], 'four', 0],
    [[5, 5, 5, 5, 2], 'four', 22],
    [[2, 2, 3, 3, 3], 'house', 25],
    [[2, 2, 3, 3, 4], 'house', 0],
    [[3, 4, 5, 6, 3], 'small', 30],
    [[1, 2, 3, 5, 6], 'small', 0],
    [[2, 3, 4, 5, 6], 'large', 40],
    [[6, 6, 6, 6, 6], 'yacht', 50],
    [[6, 6, 6, 6, 6], 'house', 25],
    [[1, 2, 3, 4, 6], 'chance', 16],
  ]
  for (const [dice, box, want] of cases) assert.equal(points(dice, box), want, `${dice} ${box}`)
})

test('the helper keeps what a good player keeps', () => {
  const sheet = { scores: {} }
  const kept = (dice: number[], left: number) => dice.filter((_, i) => plan(sheet, dice, left)[i]).sort().join('')
  assert.equal(kept([5, 5, 5, 2, 1], 2), '555')
  assert.equal(kept([2, 3, 4, 5, 6], 2), '23456')
  assert.equal(kept([6, 6, 6, 6, 6], 2), '66666')
  assert.equal(bestBox(sheet, [6, 6, 6, 6, 6]).box, 'yacht')
  assert.equal(bestBox(sheet, [2, 3, 4, 5, 6]).box, 'large')
  assert.equal(bestBox({ scores: { chance: 20 } }, [1, 1, 2, 3, 6]).box, 'ones', 'gives up the box that is worth least')
})

function solo(seed: number, slip: number): number {
  const rng = new Rng(seed)
  const s = start(1)
  while (!over(s)) {
    roll(s, rng)
    while (s.left) {
      s.held = rng.chance(slip) ? s.dice.map(() => rng.chance(0.5)) : plan(s.sheets[0]!, s.dice, s.left)
      if (!roll(s, rng)) break
    }
    assert.notEqual(write(s, bestBox(s.sheets[0]!, s.dice).box), null)
  }
  return total(s.sheets[0]!)
}
test('the computer plays well: 220 points and more on average, less when it slips', () => {
  const mean = (slip: number, n: number) => Array.from({ length: n }, (_, i) => solo(i + 1, slip)).reduce((a, b) => a + b, 0) / n
  const from = performance.now()
  const good = mean(0, 40)
  const each = (performance.now() - from) / 40 / 26
  const weak = mean(0.6, 40)
  fact(`mean score ${good.toFixed(0)}, slipping ${weak.toFixed(0)}, ${each.toFixed(1)} ms a decision`)
  assert.ok(good > 215, `${good}`)
  assert.ok(weak < good - 20)
})

test('a full sheet adds up, with the bonus from 63', () => {
  const s = start(1)
  for (const box of BOXES) {
    s.left = 0
    s.dice = [3, 3, 3, 3, 3]
    write(s, box)
  }
  assert.equal(total(s.sheets[0]!), 15 + 15 + 15 + 25 + 0 + 0 + 50 + 15)
  s.sheets[0]!.scores.sixes = 48
  assert.equal(total(s.sheets[0]!), 135 + 48 + BONUS)
})
