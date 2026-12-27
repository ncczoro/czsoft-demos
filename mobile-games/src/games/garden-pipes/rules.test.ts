import assert from 'node:assert/strict'
import test from 'node:test'
import { done, make, SIDES, turn, wet } from './rules.ts'
import { fact, span } from '../../shared/fact.ts'

test('four quarter turns bring a pipe back', () => {
  for (let pipe = 1; pipe < 16; pipe++) assert.equal(turn(pipe, 4), pipe)
  assert.equal(turn(0b0011), 0b0110)
})

test('levels 1 to 40 have a solution that waters every bed, and start unsolved', () => {
  const pars: number[] = []
  for (let level = 1; level <= 40; level++) {
    const s = make(level)
    assert.ok(!done(s), `level ${level} starts solved`)
    assert.ok(s.pipes.every((pipe) => pipe > 0))
    // Turning each pipe the counted number of times reaches the answer in exactly par turns.
    let turns = 0
    s.pipes = s.pipes.map((pipe, i) => {
      while (pipe !== s.answer[i]) {
        pipe = turn(pipe)
        turns++
      }
      return pipe
    })
    assert.equal(turns, s.par)
    pars.push(turns)
    assert.equal(wet(s).size, s.cols * s.rows)
    // A tree: one join fewer than there are pipes, so no water runs in circles.
    const ends = s.pipes.reduce((sum, pipe) => sum + SIDES.filter((bit) => pipe & bit).length, 0)
    assert.equal(ends / 2, s.cols * s.rows - 1)
  }
  fact(`40 levels solved in exactly par, ${span(pars)} turns`)
})
