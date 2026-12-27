import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { deduce, fair, lay, reveal, SIZES, start, won } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('no board needs a guess: from any first tap, certain moves alone open every safe cell', () => {
  let boards = 0
  const rng = new Rng(11)
  for (let size = 0; size < SIZES.length; size++) {
    let most = 0
    for (let n = 0; n < 40; n++) {
      const s = start(size)
      const first = rng.int(s.cols * s.rows)
      most = Math.max(most, lay(s, first, rng))
      assert.equal(s.cat.filter(Boolean).length, s.cats)
      assert.ok(!s.cat[first])
      assert.ok(fair(s, first))
      boards++
    }
    assert.ok(most < 3000, `size ${size} took up to ${most} tries`)
  }
  fact(`${boards} boards opened to the end by certain moves alone`)
})

test('what is deduced is always true', () => {
  const rng = new Rng(4)
  for (let n = 0; n < 60; n++) {
    const s = start(n % 3)
    lay(s, 20, rng)
    reveal(s, 20)
    while (!won(s)) {
      const { safe, cats } = deduce(s)
      for (const c of safe) assert.ok(!s.cat[c])
      for (const c of cats) assert.ok(s.cat[c])
      for (const c of safe) reveal(s, c)
    }
  }
})

test('the first tap opens a patch, not a single number', () => {
  const s = start(1)
  lay(s, 44, new Rng(2))
  assert.ok(reveal(s, 44).length >= 9)
})
