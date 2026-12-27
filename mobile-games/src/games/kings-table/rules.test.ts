import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { match } from '../../shared/match.ts'
import { think } from '../../shared/search.ts'
import { captures, reach, rules, start, THRONE, type Piece, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

const board = (rows: string, turn: 0 | 1): State => {
  const at = [...rows.replace(/\s/g, '')].map((c) => ({ '.': 0, a: 1, g: 2, K: 3 })[c] as Piece)
  assert.equal(at.length, 49)
  return { at, turn, king: at.indexOf(3), caught: false, quiet: 0 }
}

test('the start: 8 attackers, 4 guards, a king; attackers move first and have 40 moves', () => {
  const s = start()
  assert.deepEqual([1, 2, 3].map((p) => s.at.filter((x) => x === p).length), [8, 4, 1])
  assert.equal(s.turn, 1)
  assert.equal(rules.moves(s).length, 40)
  assert.deepEqual(reach(s, THRONE), [])
})

test('a piece is caught between two enemies, or between an enemy and a corner', () => {
  const s = rules.play(board('....... ....... ..a.... ....... ..g.a.. ....... ...K...', 1), { from: 32, to: 31 })
  assert.equal(s.at[30], 2, 'one side is not enough')
  const t = rules.play(board('....... ....... ....... ..a.... ..g.... ......a ...K...', 1), { from: 41, to: 37 })
  assert.equal(t.at[30], 0)
  assert.deepEqual(captures(board('.ga.... ....... ....... ....... ....... ....... ...K...', 1).at, 2, 1), [1])
})

test('the king wins in a corner and is caught by two in the open, by four on his throne', () => {
  const s = board('...K... ....... ....... ....... ....... ....... .......', 0)
  assert.equal(rules.winner(rules.play(s, { from: 3, to: 0 })), 0)
  const open = rules.play(board('....... .aK.a.. ....... ....... ....... ....... .......', 1), { from: 11, to: 10 })
  assert.equal(rules.winner(open), 1)
  const three = board('....... ....... ...a... ..aKa.. ....... ...a... .......', 1)
  assert.equal(rules.winner(three), null)
  assert.equal(rules.winner(rules.play(three, { from: 38, to: 31 })), 1)
})

test('the computer walks through an open door', () => {
  const s = board('....... ....... ..a.... K...... ....... ..a.... ....a..', 0)
  const { to } = think(rules, s, 4000, new Rng(1))
  assert.ok(to === 0 || to === 42)
})

test('games end, hard beats easy, and neither side is hopeless', () => {
  const { points, slowest } = match(rules, start, 5000, 40, 16, 0.3)
  const sides = [0, 0, 0]
  for (let g = 0; g < 14; g++) {
    const rng = new Rng(50 + g)
    let s = start()
    let w = rules.winner(s)
    while (w === null) {
      s = rules.play(s, rng.chance(0.12) ? rng.pick(rules.moves(s)) : think(rules, s, 900, rng))
      w = rules.winner(s)
    }
    sides[w]!++
  }
  fact(`hard against easy: ${(points * 100).toFixed(0)}% of the points, slowest move ${slowest.toFixed(0)} ms; equal players: king ${sides[0]}, attackers ${sides[1]}, drawn ${sides[2]}`)
  assert.ok(points >= 0.75, `${points}`)
  assert.ok(sides[0]! > 1 && sides[1]! > 1)
})
