import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { DAWN, MOST, POWERS, start, step, take, type Power, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

/** Walks away from whatever is close and towards gems when it is calm. */
function walk(s: State): [number, number] {
  let x = 0
  let y = 0
  for (const f of s.foes) {
    const gap = Math.hypot(f.x - s.x, f.y - s.y) || 1
    if (gap > 120) continue
    x -= ((f.x - s.x) / gap) * (120 - gap)
    y -= ((f.y - s.y) / gap) * (120 - gap)
  }
  const gem = s.gems.map((g) => ({ g, d: Math.hypot(g.x - s.x, g.y - s.y) })).sort((a, b) => a.d - b.d)[0]
  if (gem) {
    x += ((gem.g.x - s.x) / gem.d) * 34
    y += ((gem.g.y - s.y) / gem.d) * 34
  }
  const long = Math.hypot(x, y)
  return long < 1 ? [0, 0] : [x / long, y / long]
}
const LIKES: Power[] = ['spark', 'haste', 'pulse', 'orbit', 'heart', 'swift', 'magnet']

function night(seed: number, move: (s: State) => [number, number]): State {
  const rng = new Rng(seed)
  const s = start()
  while (s.hp > 0 && s.time < DAWN) {
    if (s.offer) take(s, LIKES.find((p) => s.offer!.includes(p))!)
    step(s, 1 / 60, ...move(s), rng)
    assert.ok(s.foes.length <= 90 && s.gems.length <= 71)
  }
  return s
}

test('a keeper who walks can reach the dawn; one who stands still cannot', () => {
  const walked = Array.from({ length: 12 }, (_, i) => night(i + 1, walk))
  const stood = Array.from({ length: 6 }, (_, i) => night(i + 1, () => [0, 0]))
  const won = walked.filter((s) => s.time >= DAWN).length
  fact(`walked: ${won}/12 reached dawn, times ${walked.map((s) => Math.round(s.time))}, levels ${walked.map((s) => s.level)}; stood ${stood.map((s) => Math.round(s.time))}`)
  assert.ok(won >= 5 && won <= 11, `${won} of 12`)
  assert.equal(stood.filter((s) => s.time >= DAWN).length, 0)
})

test('time stands still while an upgrade is chosen, and only an offered one can be taken', () => {
  const s = start()
  s.offer = ['spark', 'orbit', 'heart']
  assert.deepEqual(step(s, 1, 1, 0, new Rng(1)), [])
  assert.equal(s.time, 0)
  take(s, 'swift')
  assert.equal(s.powers.swift, 0)
  take(s, 'heart')
  assert.equal(s.max, 7)
  assert.equal(s.offer, null)
})

test('an upgrade at its most is not offered again', () => {
  const rng = new Rng(3)
  const s = start()
  for (const p of POWERS) if (p !== 'magnet') s.powers[p] = MOST
  s.xp = 99
  step(s, 1 / 60, 0, 0, rng)
  assert.deepEqual(s.offer, ['magnet'])
})
