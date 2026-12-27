import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { add, drop, FLOOR, LEFT, RADII, RIGHT, start, step, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

const run = (s: State, steps: number) => {
  for (let i = 0; i < steps; i++) step(s)
}

test('two equal fruits that touch become the next size, and a chain follows', () => {
  const s = start(new Rng(1))
  add(s, 0, 60, 590)
  add(s, 0, 84, 590)
  add(s, 1, 72, 545)
  add(s, 2, 72, 490)
  run(s, 120)
  assert.deepEqual(s.fruit.map((f) => f.kind), [3])
  assert.equal(s.score, 3 + 6 + 10)
})

test('fruit comes to rest inside the basket without sinking into each other', () => {
  const rng = new Rng(7)
  const s = start(rng)
  for (let i = 0; i < 26; i++) {
    drop(s, rng.range(LEFT, RIGHT), rng)
    run(s, 45)
  }
  run(s, 300)
  assert.ok(s.fruit.length > 4)
  for (const a of s.fruit) {
    const r = RADII[a.kind]!
    assert.ok(a.x >= LEFT + r - 1 && a.x <= RIGHT - r + 1 && a.y <= FLOOR - r + 1)
    assert.ok(Math.hypot(a.x - a.px, a.y - a.py) < 0.35, 'at rest')
    for (const b of s.fruit) {
      if (a.id < b.id) assert.ok(Math.hypot(a.x - b.x, a.y - b.y) > (r + RADII[b.kind]!) * 0.94, 'no overlap')
    }
  }
})

test('the same drops always give the same game: physics runs in fixed steps', () => {
  const play = () => {
    const rng = new Rng(42)
    const s = start(rng)
    for (let i = 0; i < 40; i++) {
      drop(s, 60 + ((i * 53) % 240), rng)
      run(s, 40)
    }
    return JSON.stringify(s)
  }
  assert.equal(play(), play())
})

test('a careless player reaches the line sooner or later', () => {
  const rng = new Rng(3)
  const s = start(rng)
  let drops = 0
  while (!s.over && drops < 400) {
    drop(s, rng.range(LEFT, RIGHT), rng)
    run(s, 40)
    drops++
  }
  assert.ok(s.over && drops > 25, `${drops} drops`)
  fact(`dropping fruit without looking lasts ${drops} drops`)
})
