import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { PATTERNS } from './patterns.ts'
import { cover, flip, SIZES, start, won, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('there are enough patterns, each with its own name in both languages', () => {
  assert.ok(PATTERNS.length >= Math.max(...SIZES.map(({ cols, rows }) => (cols * rows) / 2)))
  for (const lang of ['en', 'vi'] as const) assert.equal(new Set(PATTERNS.map((x) => x[lang])).size, PATTERNS.length)
})

/** Remembers everything it has seen. */
function remember(s: State): number {
  const known = new Map<number, number>()
  while (!won(s)) {
    const pair = [...known].find(([i, k]) => !s.found[i] && [...known].some(([j, m]) => j !== i && m === k && !s.found[j]))
    const fresh = s.cards.findIndex((_, i) => !known.has(i))
    const first = pair ? pair[0] : fresh
    flip(s, first)
    known.set(first, s.cards[first]!)
    const twin = [...known].find(([j, m]) => j !== first && m === s.cards[first] && !s.found[j])?.[0]
    const second = twin ?? s.cards.findIndex((_, i) => !known.has(i) && i !== first)
    flip(s, second)
    known.set(second, s.cards[second]!)
    cover(s)
  }
  return s.turns
}

test('every board has each pattern twice, and a perfect memory needs about 1.6 turns a pair', () => {
  const means: string[] = []
  SIZES.forEach(({ cols, rows }, size) => {
    let turns = 0
    for (let seed = 1; seed <= 200; seed++) {
      const s = start(size, PATTERNS.length, new Rng(seed))
      assert.equal(s.cards.length, cols * rows)
      for (const k of s.cards) assert.equal(s.cards.filter((x) => x === k).length, 2)
      turns += remember(s)
    }
    const mean = turns / 200 / ((cols * rows) / 2)
    assert.ok(mean > 1.35 && mean < 1.75, `${mean}`)
    means.push(mean.toFixed(2))
  })
  fact(`a perfect memory needs ${means.join(', ')} turns a pair on the three sizes`)
})

test('a third card cannot be opened, and the same card cannot be a pair with itself', () => {
  const s = start(0, 12, new Rng(1))
  assert.equal(flip(s, 0), 'first')
  assert.equal(flip(s, 0), null)
  const other = s.cards.findIndex((k, i) => i && k !== s.cards[0])
  assert.equal(flip(s, other), 'miss')
  assert.equal(flip(s, s.cards.findIndex((_, i) => i !== 0 && i !== other)), null)
})
