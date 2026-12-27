import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { drop, FIRST, start, step } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('what hangs over is cut off, exactly', () => {
  const s = start()
  s.x = 115
  const d = drop(s, new Rng(1))!
  assert.deepEqual(d.cut, { x: 95 + FIRST, w: 20 })
  assert.deepEqual(s.floors[1], { x: 115, w: FIRST - 20 })
  s.x = 100
  assert.deepEqual(drop(s, new Rng(1))!.cut, { x: 100, w: 15 })
  assert.deepEqual(s.floors[2], { x: 115, w: FIRST - 35 })
})

test('a miss ends the game, a near-perfect drop costs nothing', () => {
  const s = start()
  s.x = 99
  const d = drop(s, new Rng(1))!
  assert.ok(d.perfect && !d.cut)
  assert.equal(s.floors[1]!.w, FIRST)
  s.x = 95 + FIRST + 1
  assert.equal(drop(s, new Rng(1)), null)
  assert.ok(s.over)
})

test('the floor stays on screen, and never gets wider without three perfect drops in a row', () => {
  const rng = new Rng(8)
  let floors = 0
  for (let run = 0; run < 200; run++) {
    const s = start()
    while (!s.over && s.score < 80) {
      for (let i = rng.int(90) + 1; i > 0; i--) {
        step(s, 1 / 60)
        assert.ok(s.x >= 5.9 && s.x + s.w <= 354.1)
      }
      const before = s.w
      const d = drop(s, rng)
      if (d && !d.grew) assert.ok(s.w <= before)
    }
    floors += s.score
  }
  fact(`200 towers built with random taps: ${(floors / 200).toFixed(1)} floors on average`)
})
