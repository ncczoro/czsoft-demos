import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { blocker, make, path, send } from './rules.ts'
import { fact, span } from '../../shared/fact.ts'

test('levels 1 to 40 can be cleared in any order that never bumps', () => {
  const rng = new Rng(9)
  const sizes: number[] = []
  for (let level = 1; level <= 40; level++) {
    const s = make(level)
    const total = s.arrows.length
    assert.ok(total >= 4)
    sizes.push(total)
    while (s.arrows.some((a) => !a.gone)) {
      const free = s.arrows.filter((a) => !a.gone && !blocker(s, a))
      assert.ok(free.length > 0, `level ${level} is stuck`)
      assert.equal(send(s, rng.pick(free)), null)
    }
    assert.equal(s.hearts, 3)
  }
  fact(`40 levels of ${span(sizes)} arrows cleared, taking any free arrow, without a bump`)
})

test('arrows are unbroken, never overlap, and most of the board is covered', () => {
  for (let level = 1; level <= 40; level++) {
    const { cols, rows, arrows } = make(level)
    const cells = arrows.flatMap((a) => a.cells)
    assert.equal(new Set(cells).size, cells.length)
    assert.ok(cells.length > cols * rows * 0.6, `level ${level}: ${cells.length} of ${cols * rows}`)
    for (const a of arrows) {
      for (let i = 1; i < a.cells.length; i++) assert.ok([1, cols].includes(Math.abs(a.cells[i]! - a.cells[i - 1]!)))
      const road = path(cols, rows, a.cells.at(-1)!, a.dir)
      assert.ok(!road.some((cell) => a.cells.includes(cell)), 'no arrow blocks itself')
    }
  }
})

test('puzzles are puzzles: at the start, some arrows are blocked', () => {
  for (let level = 2; level <= 40; level++) {
    const s = make(level)
    assert.ok(s.arrows.some((a) => blocker(s, a)), `level ${level}`)
  }
})

test('a bump costs a heart and moves nothing', () => {
  const s = make(8)
  const stuck = s.arrows.find((a) => blocker(s, a))!
  assert.ok(send(s, stuck))
  assert.equal(s.hearts, 2)
  assert.equal(stuck.gone, false)
})
