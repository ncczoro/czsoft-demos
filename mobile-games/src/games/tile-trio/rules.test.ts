import assert from 'node:assert/strict'
import test from 'node:test'
import { covered, make, open, solve, take, TRAY } from './rules.ts'
import { fact, span } from '../../shared/fact.ts'

test('three of a kind leave the tray, and equal kinds stand together', () => {
  const s = { tiles: [0, 1, 0, 2, 0].map((kind, i) => ({ x: i * 2, y: 0, z: 0, kind, gone: false })), tray: [] as number[] }
  take(s, 0)
  take(s, 1)
  take(s, 2)
  assert.deepEqual(s.tray, [0, 0, 1])
  take(s, 3)
  assert.deepEqual(take(s, 4), { at: 2, trio: true })
  assert.deepEqual(s.tray, [1, 2])
})

test('a tile under another cannot be taken', () => {
  const s = { tiles: [{ x: 0, y: 0, z: 0, kind: 0, gone: false }, { x: 1, y: 1, z: 1, kind: 0, gone: false }], tray: [] as number[] }
  assert.ok(covered(s.tiles, s.tiles[0]!))
  assert.equal(take(s, 0), null)
  assert.deepEqual(open(s), [1])
})

test('levels 1 to 40 can be won: the solver clears every table without filling the tray', () => {
  const sizes: number[] = []
  for (let level = 1; level <= 40; level++) {
    const s = make(level)
    assert.equal(s.tiles.length % 3, 0)
    sizes.push(s.tiles.length)
    assert.ok(s.tiles.length >= 18, `level ${level} has ${s.tiles.length} tiles`)
    const counts = new Map<number, number>()
    for (const t of s.tiles) counts.set(t.kind, (counts.get(t.kind) ?? 0) + 1)
    for (const n of counts.values()) assert.equal(n % 3, 0)
    const order = solve(s, 40_000)
    assert.ok(order, `level ${level}`)
    for (const i of order) {
      assert.ok(take(s, i))
      assert.ok(s.tray.length < TRAY)
    }
    assert.ok(s.tiles.every((t) => t.gone) && !s.tray.length)
  }
  fact(`40 tables of ${span(sizes)} tiles cleared without filling the tray`)
})
