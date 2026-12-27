import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { clear, collect, COLS, fall, mix, runs, SIZE, start, swap, swaps, type Board, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

/** Makes a swap and lets every cascade finish. Returns the number of cascades. */
function play(s: State, [a, b]: [number, number], rng: Rng): number {
  swap(s.board, a, b)
  s.moves--
  let chain = 0
  for (let at = [a, b]; ; at = []) {
    const before = [...s.board]
    const hit = clear(s.board, at)
    if (!hit) break
    collect(s, hit, before, ++chain)
    fall(s, rng)
  }
  if (!swaps(s.board).length) mix(s, rng)
  return chain
}

const at = (cells: Record<number, number>): Board =>
  Array.from({ length: SIZE }, (_, i) => ({ kind: cells[i] ?? 10 + ((i % COLS) + Math.floor(i / COLS) * 2) % 5, power: 0 as const }))

test('four in a row leaves a gem that clears a whole line when it goes', () => {
  const board = at({ 0: 1, 1: 1, 2: 1, 3: 1 })
  const hit = clear(board, [2])!
  assert.deepEqual(hit.made, [2])
  assert.equal(board[2]!.power, 2)
  const next = at({ 14: 1, 15: 1, 16: 1 })
  next[15]!.power = 1
  assert.equal(clear(next)!.cleared.length, COLS)
})

test('after every cascade the board is full, has no run left and always has a move', () => {
  const rng = new Rng(5)
  const s = start(9)
  let chains = 0
  for (let i = 0; i < 1000; i++) {
    const moves = swaps(s.board)
    assert.ok(moves.length > 0)
    chains += play(s, rng.pick(moves), rng)
    assert.equal(s.board.filter(Boolean).length, SIZE)
    assert.equal(runs(s.board).length, 0)
  }
  assert.ok(chains > 1000)
})

test('levels can be won: a player who only looks one move ahead wins most tries at every level up to 20', () => {
  const wins: number[] = []
  for (let level = 1; level <= 20; level++) {
    let won = 0
    for (let n = 0; n < 12; n++) {
      const rng = new Rng(level * 100 + n)
      const s = start(level)
      while (s.moves > 0 && s.goals.some((g) => g.left)) {
        const worth = (move: [number, number]) => {
          const board = [...s.board]
          swap(board, ...move)
          const before = [...board]
          return clear(board, move)!.cleared.reduce((sum, c) => sum + (s.goals.some((g) => g.left && g.kind === before[c]!.kind) ? 3 : 1), 0)
        }
        play(s, swaps(s.board).reduce((a, b) => (worth(b) > worth(a) ? b : a)), rng)
      }
      if (s.goals.every((g) => !g.left)) won++
    }
    assert.ok(won >= 6, `level ${level}: ${won} of 12`)
    wins.push(won)
  }
  fact(`looking one move ahead won ${wins.reduce((a, b) => a + b, 0)} of 240 tries at levels 1 to 20, ${Math.min(...wins)} of 12 at the hardest`)
})
