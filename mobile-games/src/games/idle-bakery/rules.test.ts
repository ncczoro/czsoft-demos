import assert from 'node:assert/strict'
import test from 'node:test'
import { AWAY, buy, comeBack, cost, HELPERS, makes, moveOn, newStars, rate, restore, start, STEPS, tap, work, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

/** Taps three times a second and buys whatever pays for itself soonest. Returns the seconds it took. */
function until(s: State, goal: (s: State) => boolean, taps = 3): number {
  let time = 0
  while (!goal(s) && time < 6 * 3600) {
    for (let i = 0; i < taps; i++) tap(s)
    work(s, 1)
    time++
    const value = (h: (typeof HELPERS)[number]) => {
      const more = { ...s, own: { ...s.own, [h]: s.own[h] + 1 } }
      return (rate(more) - rate(s)) / cost(s, h)
    }
    const best = [...HELPERS].sort((a, b) => value(b) - value(a))[0]!
    while (buy(s, best)) if (s.own[best] % 5 === 0) break
  }
  return time
}

test('the pace is right: a first helper in seconds, the first new bakery within the hour, the second one sooner', () => {
  const s = start(0)
  const first = until(s, (x) => x.own.oven > 0)
  const star = until(s, (x) => newStars(x) >= 2)
  fact(`first oven after ${first} s, two stars after ${Math.round(star / 60)} min`)
  assert.ok(first <= 10)
  assert.ok(star > 5 * 60 && star < 60 * 60, `${star}`)
  assert.equal(moveOn(s), true)
  assert.equal(s.own.oven, 0)
  const again = until(s, (x) => newStars(x) >= 2)
  assert.ok(again < star, `${again} against ${star}`)
})

test('away from the phone the bakery works for eight hours at most, and a clock set back costs nothing', () => {
  const s = start(0)
  s.own.baker = 5
  const hour = comeBack(s, 3600_000)
  assert.equal(Math.round(hour.bread), 36_000)
  const week = comeBack(s, 3600_000 + 7 * 86_400_000)
  assert.equal(week.seconds, AWAY)
  const back = comeBack(s, 0)
  assert.equal(back.bread, 0)
})

test('buying ten at once costs the same as buying one ten times', () => {
  const one = start(0)
  one.bread = 1e9
  const ten = structuredClone(one)
  for (let i = 0; i < 10; i++) buy(one, 'stall')
  buy(ten, 'stall', 10)
  assert.ok(Math.abs(one.bread - ten.bread) <= 10)
  assert.equal(makes(ten, 'stall'), 12 * 10 * 2, `${STEPS[0]} of them count double`)
})

test('saved games survive a round trip, and nonsense starts a new one', () => {
  const s = start(5)
  s.own.oven = 7
  s.bread = 12.5
  s.total = 40
  assert.deepEqual(restore(JSON.parse(JSON.stringify(s)), 5), s)
  for (const bad of [null, 'x', 3, { bread: -4, own: 'no' }, { bread: Number.NaN }]) assert.equal(restore(bad, 9).bread, 0)
})
