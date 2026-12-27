import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { DRIFT, GRAVITY, grow, JUMP, start, step, STEP_UP, type Cloud, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('every step up can be made from anywhere on the screen, by the numbers', () => {
  const rise = JUMP ** 2 / (2 * GRAVITY)
  assert.ok(rise > STEP_UP + 40, `a jump rises ${rise}`)
  // Time until the feet come down to the highest possible next cloud.
  const air = (JUMP + Math.sqrt(JUMP ** 2 - 2 * GRAVITY * STEP_UP)) / GRAVITY
  assert.ok(air * DRIFT * 0.8 > 180, 'half the width, which is the farthest anything can be')
  for (let seed = 1; seed <= 20; seed++) {
    const rng = new Rng(seed)
    const s = start(rng)
    s.top = 60_000
    grow(s, rng)
    const way = s.clouds.filter((c) => c.kind !== 'thin').sort((a, b) => a.y - b.y)
    for (let i = 1; i < way.length; i++) assert.ok(way[i]!.y - way[i - 1]!.y <= STEP_UP)
  }
})

/** Steers to the next cloud of the way up that it will still pass on this jump. */
function climb(s: State): number {
  const peak = s.y + (s.vy > 0 ? s.vy ** 2 / (2 * GRAVITY) : 0)
  const near = (c: Cloud) => {
    const fall = (s.vy + Math.sqrt(Math.max(0, s.vy ** 2 - 2 * GRAVITY * (c.y - s.y)))) / GRAVITY
    const x = c.kind === 'drift' ? 180 + Math.sin((s.time + fall) * 0.9 + c.phase) * (180 - c.w / 2) : c.x
    let gap = x - s.x
    if (gap > 180) gap -= 360
    if (gap < -180) gap += 360
    return { gap, fall, y: c.y }
  }
  const goal = s.clouds
    .filter((c) => c.kind !== 'thin' && c.y < peak - 4 && (s.vy > 0 || c.y < s.y))
    .map(near)
    .filter((c) => Math.abs(c.gap) < c.fall * DRIFT * 0.85 + 24)
    .sort((a, b) => b.y - a.y)[0]
  return goal ? Math.max(-1, Math.min(1, goal.gap / 14)) : 0
}

test('a climber who picks the next cloud goes 2000 m up on every one of 12 ways', () => {
  for (let seed = 1; seed <= 12; seed++) {
    const rng = new Rng(seed)
    const s = start(rng)
    while (!s.over && s.top < 20_000) {
      step(s, 1 / 60, climb(s), rng)
      assert.ok(s.clouds.length < 60)
    }
    assert.equal(s.over, false, `way ${seed} at ${Math.round(s.top)}`)
  }
  fact('12 ways climbed to 2000 m without a fall')
})

test('a thin cloud holds once', () => {
  const rng = new Rng(1)
  const s = start(rng)
  s.clouds = [{ x: 180, y: 50, w: 60, kind: 'thin', phase: 0, home: 0, gone: false, star: false }]
  Object.assign(s, { x: 180, y: 54, vy: -10, top: 54 })
  let events = step(s, 1 / 60, 0, rng)
  while (!events.length) events = step(s, 1 / 60, 0, rng)
  assert.deepEqual(events, ['thin'])
  assert.ok(s.vy > 0)
  while (!s.over) step(s, 1 / 60, 0, rng)
})
