import assert from 'node:assert/strict'
import test from 'node:test'
import { around } from '../../engine/grid.ts'
import { clashes, done, make, solve, STAR } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('levels 1 to 40 have exactly one answer', () => {
  for (let level = 1; level <= 40; level++) {
    const p = make(level)
    assert.deepEqual(solve(p, 3), [p.answer], `level ${level}`)
    const marks = Array<number>(p.n * p.n).fill(0)
    p.answer.forEach((x, y) => (marks[y * p.n + x] = STAR))
    assert.ok(done(p, marks))
  }
  fact(`40 levels from ${make(1).n} × ${make(1).n} to ${make(40).n} × ${make(40).n}, each with exactly one answer`)
})

test('every room is one connected piece with one star', () => {
  for (let level = 1; level <= 40; level += 3) {
    const { n, room, answer } = make(level)
    for (let r = 0; r < n; r++) {
      const cells = room.flatMap((v, i) => (v === r ? [i] : []))
      const seen = new Set([cells[0]!])
      for (const c of seen) for (const next of around(c, n, n)) if (room[next] === r) seen.add(next)
      assert.equal(seen.size, cells.length)
      assert.equal(answer.filter((x, y) => room[y * n + x] === r).length, 1)
    }
  }
})

test('touching stars clash, even in different rows, columns and rooms', () => {
  const p = make(1)
  const marks = Array<number>(p.n * p.n).fill(0)
  marks[0] = marks[p.n + 1] = STAR
  assert.deepEqual([...clashes(p, marks)], [0, p.n + 1])
})
