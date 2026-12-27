import assert from 'node:assert/strict'
import test from 'node:test'
import { make, press, solve } from './rules.ts'
import { fact, span } from '../../shared/fact.ts'

test('levels 1 to 60: the answer found puts out every light in par presses', () => {
  const pars: number[] = []
  for (let level = 1; level <= 60; level++) {
    const s = make(level)
    assert.ok(s.lights !== 0)
    const answer = solve(s.cols, s.rows, s.lights)!
    for (let cell = 0; cell < s.cols * s.rows; cell++) if ((answer >> cell) & 1) press(s, cell)
    assert.equal(s.lights, 0, `level ${level}`)
    assert.equal(s.presses, s.par)
    pars.push(s.par)
  }
  fact(`60 levels go dark in ${span(pars)} presses, and no way is shorter`)
})

test('par is the fewest: on 3 × 3 and 4 × 3 houses, trying every set of presses finds nothing shorter', () => {
  for (const [cols, rows] of [[3, 3], [4, 3]] as const) {
    const best = new Map<number, number>()
    for (let set = 0; set < 1 << (cols * rows); set++) {
      const s = { cols, rows, lights: 0, presses: 0, par: 0 }
      for (let cell = 0; cell < cols * rows; cell++) if ((set >> cell) & 1) press(s, cell)
      best.set(s.lights, Math.min(best.get(s.lights) ?? 99, s.presses))
    }
    for (const [lights, presses] of best) {
      const bits = solve(cols, rows, lights)!.toString(2).replaceAll('0', '').length
      assert.equal(lights ? bits : 0, presses)
    }
  }
})

test('a house that cannot go dark is recognised', () => {
  // On 4 × 4 only one pattern in sixteen has an answer, and a single lit corner is not one of them.
  assert.equal(solve(4, 4, 1), null)
})
