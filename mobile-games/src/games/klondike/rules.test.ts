import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { best, deal, draw, find, move, start, won, type State } from './rules.ts'
import { solve } from './solve.ts'
import { fact } from '../../shared/fact.ts'

const all = (s: State) => [...s.stock, ...s.waste, ...s.cols.flat(), ...s.home.flatMap((n, suit) => Array.from({ length: n }, (_, r) => suit * 13 + r))]

test('every game that is dealt can be won: the solution is played out under the real rules', () => {
  let slowest = 0
  for (let seed = 1; seed <= 60; seed++) {
    const from = performance.now()
    const s = start(new Rng(seed))
    slowest = Math.max(slowest, performance.now() - from)
    const way = solve(s, 2500)!
    for (const { card, to } of way) {
      // A card from the stock has to be drawn first, going round if need be.
      for (let n = 0; find(s, card) === null; n++) {
        assert.ok(n < 60)
        draw(s)
      }
      assert.equal(move(s, card, to), true)
    }
    assert.ok(won(s), `deal ${seed}`)
  }
  fact(`slowest deal ${slowest.toFixed(0)} ms`)
  assert.ok(slowest < 1500)
})

test('no card is lost or doubled, whatever is tried', () => {
  const rng = new Rng(4)
  for (let g = 0; g < 30; g++) {
    const s = deal(rng)
    for (let i = 0; i < 300; i++) {
      if (rng.chance(0.4)) draw(s)
      else move(s, rng.int(52), rng.chance(0.3) ? 'home' : rng.int(7))
    }
    assert.equal(new Set(all(s)).size, 52)
    assert.equal(all(s).length, 52)
    s.cols.forEach((c, i) => assert.ok(!c.length || s.hidden[i]! < c.length, 'the last card is always open'))
  }
})

test('columns go down in turning colours, kings start empty ones, homes go up from the ace', () => {
  const [spade, heart] = [(r: number) => r - 1, (r: number) => 13 + r - 1]
  const s: State = { stock: [], waste: [], home: [0, 0, 0, 0], cols: [[heart(8)], [spade(7)], [spade(13)], [], [spade(1)], [heart(6), 26 + 4], []], hidden: [0, 0, 0, 0, 0, 0, 0], moves: 0 }
  assert.equal(move(s, spade(7), 0), true)
  assert.equal(move(s, heart(6), 0), true, 'a run moves together')
  assert.deepEqual(s.cols[0], [heart(8), spade(7), heart(6), 30])
  assert.equal(move(s, heart(6), 3), false, 'only a king may go to an empty column')
  assert.equal(best(s, spade(1)), 'home')
  assert.equal(move(s, spade(1), 'home'), true)
  assert.equal(move(s, spade(13), 'home'), false)
  assert.equal(best(s, spade(13)), null)
})
