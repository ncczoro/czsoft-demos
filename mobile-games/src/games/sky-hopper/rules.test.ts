import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { KITE_X, lift, start, step } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('every gate can be passed: a simple pilot flies through 150 of them on each of 12 courses', () => {
  for (let seed = 1; seed <= 12; seed++) {
    const rng = new Rng(seed)
    const s = start(rng)
    lift(s)
    while (s.score < 150 && !s.over) {
      const next = s.gates.find((g) => g.x > KITE_X - 40)!
      // One rule is enough: lift when a little below the middle of the next opening.
      if (s.y > next.y + next.gap * 0.26) lift(s)
      step(s, 1 / 60, rng)
    }
    assert.equal(s.score, 150, `course ${seed}`)
  }
  fact('12 courses of 150 gates flown without a crash, by one simple rule')
})

test('without a tap the kite waits; with one it falls to the ground in the end', () => {
  const rng = new Rng(1)
  const s = start(rng)
  for (let i = 0; i < 300; i++) step(s, 1 / 60, rng)
  assert.equal(s.over, false)
  lift(s)
  for (let i = 0; i < 300 && !s.over; i++) step(s, 1 / 60, rng)
  assert.ok(s.over)
})
