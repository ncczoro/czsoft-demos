import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { after, deal, fits, N, place, placeable, start, stuck, type Piece, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

/** Plays the move that clears the most, then keeps the board tidy: a stand-in for a careful player. */
export function greedy(s: State): [index: number, x: number, y: number] | null {
  let best: [number, number, number] | null = null
  let top = -Infinity
  s.hand.forEach((piece, i) => {
    if (!piece) return
    for (let y = 0; y < N; y++) {
      for (let x = 0; x < N; x++) {
        if (!fits(s.board, piece, x, y)) continue
        const next = after(s.board, piece, x, y)
        let score = -2 * next.filter((c) => c >= 0).length
        for (let k = 0; k < N * N; k++) {
          if (k % N < N - 1 && next[k]! >= 0 !== next[k + 1]! >= 0) score -= 1
          if (k < N * (N - 1) && next[k]! >= 0 !== next[k + N]! >= 0) score -= 1
        }
        if (score > top) {
          top = score
          best = [i, x, y]
        }
      }
    }
  })
  return best
}

test('a full row and a full column clear together and score more than one line', () => {
  const rng = new Rng(1)
  const s = start(rng)
  for (let k = 1; k < N; k++) {
    s.board[k] = 0
    s.board[k * N] = 0
  }
  s.hand[0] = { cells: [[0, 0]], w: 1, h: 1, hue: 2 }
  const done = place(s, 0, 0, 0, rng)
  assert.equal(done?.cleared.length, 2)
  assert.equal(done.gained, 41)
  assert.ok(s.board.every((c) => c === -1))
})

test('a piece cannot cover another or leave the board', () => {
  const s = start(new Rng(2))
  const bar: Piece = { cells: [[0, 0], [1, 0], [2, 0]], w: 3, h: 1, hue: 0 }
  s.board[2] = 1
  assert.equal(fits(s.board, bar, 0, 0), false)
  assert.equal(fits(s.board, bar, 6, 3), false)
  assert.equal(fits(s.board, bar, 5, 3), true)
})

test('every hand dealt in 60 games can be placed in full', () => {
  let hands = 0
  for (let seed = 0; seed < 60; seed++) {
    const rng = new Rng(seed)
    const s = start(rng)
    for (let turn = 0; turn < 120 && !stuck(s); turn++) {
      if (s.hand.every(Boolean)) {
        hands++
        assert.ok(placeable(s.board, s.hand as Piece[], { left: 200_000 }), `seed ${seed}, turn ${turn}`)
      }
      const move = greedy(s)
      if (!move) break
      place(s, ...move, rng)
    }
  }
  assert.ok(hands > 500)
  fact(`${hands} hands dealt in 60 games; every one could be placed in full`)
})

test('a crowded board still gets a hand that fits', () => {
  const board = Array.from({ length: N * N }, (_, i) => ((i + Math.floor(i / N)) % 2 ? 0 : -1))
  assert.ok(placeable(board, deal(board, new Rng(5)), { left: 200_000 }))
})
