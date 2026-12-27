import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { match } from '../../shared/match.ts'
import { flies, inMill, MILLS, NEXT, place, rules, start, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('the board has 24 points, 32 lines and 16 rows of three', () => {
  assert.equal(new Set(NEXT.map((_, i) => `${place(i).x},${place(i).y}`)).size, 24)
  assert.equal(NEXT.flat().length / 2, 32)
  assert.equal(MILLS.length, 16)
  for (const [a, b, c] of MILLS) {
    assert.ok(NEXT[a!]!.includes(b!) && NEXT[b!]!.includes(c!))
    const [p, q, r] = [place(a!), place(b!), place(c!)]
    assert.ok((p.x === q.x && q.x === r.x) || (p.y === q.y && q.y === r.y), 'a row is straight')
  }
})

test('games always end, and pieces never appear from nowhere', () => {
  const rng = new Rng(2)
  const ends = { 0: 0, 1: 0, 2: 0 }
  for (let g = 0; g < 200; g++) {
    let s = start()
    let w = rules.winner(s)
    for (let n = 0; w === null; n++) {
      assert.ok(n < 2000)
      for (const side of [0, 1] as const) assert.ok(s.hand[side] + s.at.filter((p) => p === side).length <= 9)
      s = rules.play(s, rng.pick(rules.moves(s)))
      w = rules.winner(s)
    }
    ends[w]++
  }
  assert.ok(ends[0] && ends[1])
})

const put = (zero: number[], one: number[], turn: 0 | 1 = 0): State => ({ ...start(), at: start().at.map((_, i) => (zero.includes(i) ? 0 : one.includes(i) ? 1 : -1)), hand: [0, 0], turn })

test('closing a mill takes a piece, but not one from a mill while another stands free', () => {
  const s = rules.play(put([0, 1, 3, 12], [8, 9, 10, 20]), { from: 3, to: 2 })
  assert.ok(inMill(s, 0) && s.take)
  assert.equal(s.turn, 0, 'the same side goes on')
  assert.deepEqual(rules.moves(s), [{ take: 20 }])
  const next = rules.play(s, { take: 20 })
  assert.equal(next.turn, 1)
  assert.equal(next.at[20], -1)
})

test('with three left a side may jump; with two it has lost; without a move too', () => {
  const s = put([0, 9, 18], [4, 5, 6, 7])
  assert.ok(flies(s, 0))
  assert.equal(rules.moves(s).length, 3 * (24 - 7))
  assert.equal(rules.winner(put([0, 9], [4, 5, 6])), 1)
  assert.equal(rules.winner(put([0, 2, 4, 6], [1, 3, 5, 7])), 1)
})

test('hard beats easy', () => {
  const { points, slowest } = match(rules, start, 6000, 40, 12, 0.3)
  fact(`hard against easy: ${(points * 100).toFixed(0)}% of the points, slowest move ${slowest.toFixed(0)} ms`)
  assert.ok(points >= 0.75, `${points}`)
})
