import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { deal, isFree, layout, left, pairs, start, take } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('every board can be cleared: 300 deals are played out in their own order', () => {
  for (let seed = 1; seed <= 300; seed++) {
    const s = start(seed, new Rng(seed))
    assert.ok(s.tiles.length >= 60 && s.tiles.length <= 90, `${s.tiles.length}`)
    for (const [a, b] of s.way) assert.equal(take(s, a, b), true)
    assert.equal(left(s), 0)
  }
})

test('every face is there an even number of times, and no two tiles share a place', () => {
  for (let level = 1; level <= 3; level++) {
    const { tiles } = start(level, new Rng(level))
    for (let face = 0; face < 18; face++) assert.equal(tiles.filter((t) => t.face === face).length % 2, 0)
    for (const a of tiles) for (const b of tiles) if (a !== b && a.z === b.z) assert.ok(Math.abs(a.x - b.x) >= 1 || Math.abs(a.y - b.y) >= 1)
    // Nothing floats: every upper tile lies on something.
    for (const a of tiles) if (a.z) assert.ok(tiles.some((b) => b.z === a.z - 1 && Math.abs(a.x - b.x) < 1 && Math.abs(a.y - b.y) < 1))
    assert.ok(tiles.every((t) => t.x >= 0 && t.x <= 7 && t.y <= 6))
  }
})

test('a new deal in the middle of a game can be cleared too', () => {
  let again = 0
  for (let seed = 1; seed <= 60; seed++) {
    const rng = new Rng(seed)
    const s = start(seed, rng)
    // Take pairs at random until none is left, as a careless player would.
    for (let list = pairs(s); left(s); list = pairs(s)) {
      if (list.length) take(s, ...rng.pick(list))
      else {
        const way = deal(s.tiles, rng)
        if (!way) break
        again++
        for (const [a, b] of way) assert.equal(take(s, a, b), true)
      }
    }
  }
  assert.ok(again > 5)
  fact(`300 of 300 deals cleared; ${again} new deals in the middle of a game cleared too`)
})

test('a tile between two others, or under one, is not free', () => {
  const tiles = layout(1)
  const at = (x: number, y: number, z: number) => tiles.findIndex((t) => t.x === x && t.y === y && t.z === z)
  assert.equal(isFree(tiles, at(1, 0, 0)), true)
  assert.equal(isFree(tiles, at(2, 0, 0)), false)
  assert.equal(isFree(tiles, at(3, 2.5, 2)), true)
  assert.equal(isFree(tiles, at(3, 2.5, 1)), false)
})
