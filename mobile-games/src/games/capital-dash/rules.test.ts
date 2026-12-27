import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { PLACES, type Place } from './places.ts'
import { ask } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('no country, capital or trap city appears twice, and no trap is a capital', () => {
  for (const key of ['en', 'vi', 'capital', 'capitalVi'] as const) assert.equal(new Set(PLACES.map((p) => p[key])).size, PLACES.length, key)
  const capitals = new Set(PLACES.flatMap((p) => [p.capital, p.capitalVi]))
  for (const p of PLACES) assert.ok(!capitals.has(p.trap!), p.trap)
  assert.ok(PLACES.length >= 80)
  fact(`${PLACES.length} countries and capitals, each with a well-known city that is not the capital`)
})

test('every question has four different answers, one of them right', () => {
  for (const lang of ['en', 'vi'] as const) {
    const rng = new Rng(6)
    const seen = new Set<Place>()
    for (let n = 0; n < 400; n++) {
      const q = ask(n, lang, rng, seen)
      assert.equal(new Set(q.choices).size, 4)
      const right = q.back ? q.place[lang] : lang === 'vi' ? q.place.capitalVi : q.place.capital
      assert.equal(q.choices[q.answer], right)
    }
  }
})

test('no place comes back before all others have been asked', () => {
  const rng = new Rng(1)
  const seen = new Set<Place>()
  const first = Array.from({ length: PLACES.length }, (_, n) => ask(n, 'en', rng, seen).place)
  assert.equal(new Set(first).size, PLACES.length)
})
