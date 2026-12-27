import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { brew, drop, hope, serve, start, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('two of a kind merge, different items swap, and the top rank does not merge', () => {
  const s = start(1)
  s.board[0] = { chain: 0, rank: 1 }
  s.board[1] = { chain: 0, rank: 1 }
  s.board[2] = { chain: 1, rank: 1 }
  assert.equal(drop(s, 0, 1), 'merge')
  assert.deepEqual(s.board[1], { chain: 0, rank: 2 })
  assert.equal(drop(s, 1, 2), 'move')
  assert.deepEqual(s.board[1], { chain: 1, rank: 1 })
  s.board[3] = { chain: 0, rank: 6 }
  s.board[4] = { chain: 0, rank: 6 }
  assert.equal(drop(s, 3, 4), 'move')
})

/** Serves one guest at a time, and brews only when a first-rank item is missing. */
function work(s: State, rng: Rng): void {
  while (s.orders.length && serveFirst(s, rng));
}
function serveFirst(s: State, rng: Rng): boolean {
  for (;;) {
    if (serve(s, 0)) return true
    const used = new Set<number>()
    /** Finds or makes one item. False once it has changed the board: then look again. */
    const have = (chain: 0 | 1, rank: number): number => {
      const cell = s.board.findIndex((item, i) => item?.chain === chain && item.rank === rank && !used.has(i))
      if (cell >= 0) {
        used.add(cell)
        return cell
      }
      if (rank === 1) return brew(s, chain, rng) < 0 ? -2 : -1
      const a = have(chain, rank - 1)
      if (a < 0) return a
      const b = have(chain, rank - 1)
      if (b < 0) return b
      drop(s, a, b)
      return -1
    }
    for (const want of s.orders[0]!.wants) {
      const got = have(want.chain, want.rank)
      if (got === -2) return false
      if (got === -1) break
    }
  }
}

test('every day can be finished: the beans always cover the orders, even without a lucky double', () => {
  for (let day = 1; day <= 40; day++) {
    for (let seed = 0; seed < 25; seed++) {
      const s = start(day)
      work(s, new Rng(day * 1000 + seed))
      assert.equal(s.served, s.total, `day ${day}`)
      assert.ok(s.board.filter(Boolean).length < 25)
    }
  }
  fact('1,000 days worked (days 1 to 40, 25 times each), every guest served')
})

test('the day ends early only when no order can be filled any more', () => {
  const s = start(1)
  s.orders = [{ guest: 0, wants: [{ chain: 0, rank: 3 }] }]
  s.beans = 0
  s.board[0] = { chain: 0, rank: 2 }
  s.board[1] = { chain: 0, rank: 1 }
  assert.equal(hope(s), false)
  s.board[2] = { chain: 0, rank: 1 }
  assert.equal(hope(s), true, 'two beans make a cup, two cups make the coffee')
})
