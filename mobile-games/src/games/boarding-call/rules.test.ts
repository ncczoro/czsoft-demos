import assert from 'node:assert/strict'
import test from 'node:test'
import { BENCH, call, copy, left, make, SEATS, solve, stuck, way } from './rules.ts'
import { fact, span } from '../../shared/fact.ts'

test('levels 1 to 40: a full solution exists, and playing it back empties the hall', () => {
  const crowds: number[] = []
  for (let level = 1; level <= 40; level++) {
    const s = make(level)
    const people = s.hall.filter((c) => c >= 0)
    assert.equal(people.length, s.buses.length * SEATS)
    crowds.push(people.length)
    for (const c of new Set(s.buses)) assert.equal(people.filter((p) => p === c).length, s.buses.filter((b) => b === c).length * SEATS)
    const calls = solve(s, 60_000)
    assert.ok(calls, `level ${level}`)
    for (const cell of calls) {
      assert.ok(call(s, cell))
      assert.ok(s.bench.length <= BENCH)
    }
    assert.equal(left(s), 0)
    assert.equal(s.bus, s.buses.length)
  }
  fact(`40 levels with ${span(crowds)} people, all of them brought aboard`)
})

test('people behind others cannot be called, and a full bench stops all but the right colour', () => {
  const s = { cols: 2, rows: 2, hall: [0, 1, 2, -1], buses: [1, 0], bus: 0, aboard: 0, bench: [] as number[] }
  assert.equal(way(s, 2), null)
  assert.equal(call(s, 2), null)
  s.bench = [2, 2, 2, 2, 2]
  assert.equal(call(copy(s), 0), null)
  assert.equal(stuck(s), false, 'the right colour can still board')
  assert.equal(call(s, 1), 'bus')
  assert.ok(stuck(s))
})

test('a full bus leaves and the bench boards the next one', () => {
  const s = { cols: 3, rows: 1, hall: [0, -1, -1], buses: [0, 1, 2], bus: 0, aboard: 2, bench: [1, 1, 2, 1] }
  call(s, 0)
  assert.deepEqual([s.bus, s.aboard, s.bench], [2, 1, []])
})
