import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { CHANCE, choose, HOME, moves, pass, play, start, throwDice, winner, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

type Mind = (s: State, rng: Rng) => number
function game(seed: number, minds: [Mind, Mind]): { winner: 0 | 1; throws: number } {
  const rng = new Rng(seed)
  let s: State = { ...start(), turn: (seed % 2) as 0 | 1 }
  for (let throws = 1; ; throws++) {
    assert.ok(throws < 2000)
    s = { ...s, roll: throwDice(rng).reduce((a, b) => a + b, 0) }
    s = moves(s).length ? play(s, minds[s.turn](s, rng)) : pass(s)
    // Never two pieces on one square, on either side or in the middle.
    for (const side of s.at) {
      const on = side.filter((p) => p > 0 && p < HOME)
      assert.equal(new Set(on).size, on.length)
    }
    assert.ok(!s.at[0].some((p) => p >= 5 && p <= 12 && s.at[1].includes(p)))
    const w = winner(s)
    if (w !== null) return { winner: w, throws }
  }
}
const lucky: Mind = (s, rng) => rng.pick(moves(s))
const easy: Mind = (s, rng) => (rng.chance(0.45) ? lucky(s, rng) : choose(s, 0, rng))
const hard: Mind = (s, rng) => choose(s, 1, rng)

test('the four dice give 0 to 4 as often as four coins do', () => {
  const rng = new Rng(1)
  const seen = [0, 0, 0, 0, 0]
  for (let i = 0; i < 16_000; i++) seen[throwDice(rng).reduce((a, b) => a + b, 0)]!++
  seen.forEach((n, i) => assert.ok(Math.abs(n / 16_000 - CHANCE[i]!) < 0.015))
  assert.equal(CHANCE.reduce((a, b) => a + b, 0), 1)
})

test('every game ends, and hard beats easy although luck has its say', () => {
  let won = 0
  let throws = 0
  for (let seed = 1; seed <= 200; seed++) {
    const first = seed % 4 < 2
    const g = game(seed, first ? [hard, easy] : [easy, hard])
    throws += g.throws
    if (g.winner === (first ? 0 : 1)) won++
  }
  fact(`hard won ${won} of 200, ${Math.round(throws / 200)} throws a game`)
  assert.ok(won >= 130, `${won}`)
})

const at = (zero: number[], one: number[], roll: number | null): State => {
  const fill = (a: number[]) => [...a, ...Array<number>(7 - a.length).fill(0)]
  return { at: [fill(zero), fill(one)], turn: 0, roll }
}

test('hits, rosettes and the way home', () => {
  // A hit sends the other piece back to the start.
  const hit = play(at([5], [7], 2), 0)
  assert.equal(hit.at[1][0], 0)
  assert.equal(hit.turn, 1)
  // The middle rosette is safe: nobody can be hit there.
  assert.ok(!moves(at([6], [8], 2)).includes(0))
  // Landing on a rosette throws again.
  assert.equal(play(at([2], [], 2), 0).turn, 0)
  // Home needs the exact throw.
  assert.ok(!moves(at([13], [], 3)).includes(0))
  assert.ok(moves(at([13], [], 2)).includes(0))
  // Squares 1 to 4 are private: same number, different places.
  assert.equal(play(at([1], [3], 2), 0).at[1][0], 3)
})
