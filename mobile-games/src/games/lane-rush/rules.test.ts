import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { LANES, start, steer, step } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('there is always a way through: a rider who follows the open lane goes 100,000 units on every road', () => {
  for (let seed = 1; seed <= 8; seed++) {
    const rng = new Rng(seed)
    const s = start(rng)
    while (s.far < 100_000 && !s.over) {
      // Turns only once the row before is behind, as a person would.
      const next = s.rows.find((row) => row.at > s.far - 66)!
      if (s.lane !== next.open) steer(s, Math.sign(next.open - s.lane))
      step(s, 1 / 60, rng)
    }
    assert.equal(s.over, false, `road ${seed} at ${Math.round(s.far)}`)
    assert.ok(s.coins > 50)
  }
  fact('8 roads of 100,000 units ridden to the end without a crash')
})

test('no row is closed, and the open lane moves by one at most', () => {
  const rng = new Rng(4)
  const s = start(rng)
  let last = s.rows[0]!
  for (let i = 0; i < 3000; i++) {
    s.lane = 1
    s.over = false
    step(s, 1 / 60, rng)
    for (const row of s.rows) {
      if (row.at <= last.at) continue
      assert.ok(!row.things[row.open] || row.things[row.open] === 'coin')
      assert.ok(Math.abs(row.open - last.open) <= 1 && row.open >= 0 && row.open < LANES)
      last = row
    }
  }
})

test('hitting a car ends the ride', () => {
  const rng = new Rng(2)
  const s = start(rng)
  s.rows = [{ at: 120, things: [null, 'car', null], open: 0 }]
  assert.equal(step(s, 1 / 60, rng), null)
  let got: string | null = null
  for (let i = 0; i < 60 && !got; i++) got = step(s, 1 / 60, rng)
  assert.equal(got, 'crash')
})
