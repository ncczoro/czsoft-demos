import assert from 'node:assert/strict'
import test from 'node:test'
import type { Dir } from '../../engine/index.ts'
import { Rng } from '../../engine/rng.ts'
import { ahead, COLS, ROWS, start, step, turn, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

const DIRS: Dir[] = ['up', 'right', 'down', 'left']

/** The first step of the shortest free way to the food; otherwise any step that does not crash. */
function steer(s: State): void {
  const from = new Map<number, Dir | null>([[s.body[0]!, null]])
  const queue: { body: number[]; first: Dir | null }[] = [{ body: s.body, first: null }]
  for (const node of queue) {
    for (const dir of DIRS) {
      const next = ahead({ ...s, body: node.body }, dir)
      if (next < 0 || from.has(next) || s.body.slice(0, -1).includes(next)) continue
      from.set(next, dir)
      const first = node.first ?? dir
      if (next === s.food) return turn(s, first)
      queue.push({ body: [next], first })
    }
  }
  const safe = DIRS.find((dir) => ahead(s, dir) >= 0 && !s.body.slice(0, -1).includes(ahead(s, dir)))
  if (safe) turn(s, safe)
}

test('a careful player grows past 40 cells, and food never lands on the caterpillar', () => {
  const lengths: number[] = []
  for (const open of [false, true]) {
    const rng = new Rng(5)
    const s = start(open, rng)
    for (let i = 0; i < 4000 && !s.over && s.body.length < 45; i++) {
      steer(s)
      step(s, rng)
      assert.ok(!s.body.includes(s.food))
      assert.equal(new Set(s.body).size, s.body.length)
    }
    assert.ok(s.body.length >= 40, `${s.body.length} cells`)
    lengths.push(s.body.length)
  }
  fact(`a player who takes the shortest free way grows to ${lengths.join(' and ')} cells, with a fence and without`)
})

test('it cannot turn back into itself, and two quick turns both count', () => {
  const s = start(false, new Rng(1))
  turn(s, 'left')
  assert.deepEqual(s.turns, [])
  turn(s, 'up')
  turn(s, 'left')
  step(s, new Rng(1))
  step(s, new Rng(1))
  assert.equal(s.dir, 'left')
  assert.equal(s.over, false)
})

test('the fence stops it, open edges bring it back on the other side', () => {
  const s = start(false, new Rng(1))
  s.body = [COLS - 1]
  s.dir = 'right'
  assert.equal(ahead(s, 'right'), -1)
  s.open = true
  assert.equal(ahead(s, 'right'), 0)
  assert.equal(ahead(s, 'up'), (ROWS - 1) * COLS + COLS - 1)
})

test('it may follow its own tail', () => {
  const s = start(false, new Rng(1))
  s.food = 100
  s.body = [0, COLS, COLS + 1, 1]
  s.dir = 'up'
  turn(s, 'right')
  step(s, new Rng(1))
  assert.equal(s.over, false)
})
