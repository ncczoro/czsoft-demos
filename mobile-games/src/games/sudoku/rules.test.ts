import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { done, GIVEN, make, sees, solve, write } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('every puzzle has exactly one solution at every difficulty', () => {
  const shown: string[] = []
  for (let difficulty = 0; difficulty < 3; difficulty++) {
    for (let seed = 1; seed <= 12; seed++) {
      const s = make(difficulty, new Rng(seed))
      const given = s.given.filter(Boolean).length
      assert.ok(given <= GIVEN[difficulty]! + 1 && given >= GIVEN[difficulty]! - 1, `${given} given`)
      const found = solve(s.cells, 3)
      assert.equal(found.length, 1)
      assert.deepEqual(found[0], s.answer)
      for (let a = 0; a < 81; a++) for (let b = 0; b < a; b++) if (sees(a, b)) assert.notEqual(s.answer[a], s.answer[b])
    }
    shown.push(String(GIVEN[difficulty]))
  }
  fact(`36 puzzles with about ${shown.join(', ')} digits given, each with exactly one solution`)
})

test('the solver finds more than one solution when there is one, and none for a broken grid', () => {
  assert.equal(solve(Array(81).fill(0), 5).length, 5)
  const broken = Array<number>(81).fill(0)
  broken[0] = broken[8] = 7
  assert.equal(solve(broken).length, 0)
})

test('a wrong digit counts as a mistake; right ones finish the puzzle and clear notes', () => {
  const s = make(0, new Rng(3))
  const i = s.cells.indexOf(0)
  const mate = s.cells.findIndex((d, c) => !d && c !== i && sees(i, c))
  s.notes[mate] = 1 << s.answer[i]!
  assert.equal(write(s, i, (s.answer[i]! % 9) + 1), false)
  assert.equal(s.mistakes, 1)
  assert.equal(write(s, i, s.answer[i]!), true)
  assert.equal(s.notes[mate], 0)
  s.answer.forEach((d, c) => write(s, c, d))
  assert.ok(done(s))
})
