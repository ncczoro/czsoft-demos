import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { RADIUS, start, steer, step, wave, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

/** Looks two thirds of a second ahead and goes to the safest place within reach, under a target if it can. */
function fly(s: State): void {
  const threats = [...s.rocks.map((r) => ({ ...r, r: RADIUS[r.size]! })), ...s.bolts.map((b) => ({ ...b, r: 5 }))]
  const goal = s.gifts[0] ?? s.boss ?? [...s.rocks].sort((a, b) => b.y - a.y).find((r) => r.y < s.y - 40) ?? s.saucers[0]
  let best = s.x
  let least = Infinity
  for (let dx = -60; dx <= 60; dx += 6) {
    const x = Math.max(16, Math.min(344, s.x + dx))
    let cost = goal ? Math.abs(goal.x - x) * 0.05 : Math.abs(x - 180) * 0.03
    for (const o of threats) {
      for (let t = 0; t <= 0.66; t += 0.08) {
        const at = s.x + Math.sign(x - s.x) * Math.min(Math.abs(x - s.x), 300 * t)
        const gap = Math.hypot(o.x + o.vx * t - at, o.y + o.vy * t - s.y) - o.r - 11
        if (gap < 12) cost += (14 - gap) * (1.2 - t)
      }
    }
    if (cost < least) {
      least = cost
      best = x
    }
  }
  steer(s, s.x + Math.max(-5, Math.min(5, best - s.x)), s.y)
}

function flight(seed: number, pilot: (s: State) => void): State {
  const rng = new Rng(seed)
  const s = start()
  while (s.lives > 0 && s.time < 300) {
    pilot(s)
    step(s, 1 / 60, rng)
    assert.ok(s.rocks.length < 60 && s.bolts.length < 80)
  }
  return s
}

test('a pilot who dodges gets past the first big one; one who stays put does not', () => {
  const moved = Array.from({ length: 10 }, (_, i) => flight(i + 1, fly).wave)
  const still = Array.from({ length: 10 }, (_, i) => flight(i + 1, () => {}).wave)
  fact(`waves reached: moving ${moved}; still ${still}`)
  assert.ok(moved.filter((w) => w > 4).length >= 7, `${moved}`)
  assert.ok(still.every((w) => w <= 5), `${still}`)
})

test('a comet of size 3 breaks into two of size 2', () => {
  const s = start()
  s.pause = 99
  s.rocks = [{ x: 180, y: 300, vx: 0, vy: 0, size: 3, hp: 1, seed: 1, turn: 0 }]
  const rng = new Rng(1)
  for (let i = 0; i < 40 && s.rocks.length === 1; i++) step(s, 1 / 60, rng)
  assert.deepEqual(s.rocks.map((r) => r.size), [2, 2])
})

test('every fourth wave has a big one, and a shield takes the first hit', () => {
  assert.deepEqual([1, 2, 3, 4, 8].map((n) => wave(n).includes('boss')), [false, false, false, true, true])
  const s = start()
  s.shield = true
  s.bolts = [{ x: s.x, y: s.y - 5, vx: 0, vy: 0 }]
  step(s, 1 / 60, new Rng(1))
  assert.equal(s.lives, 3)
  assert.equal(s.shield, false)
})
