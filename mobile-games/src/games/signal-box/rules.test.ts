import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { start, stationsAt, step, toggle, wayTo, where } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('every train can be brought home on levels 1 to 40, with at most three taps a second', () => {
  let trains = 0
  for (let level = 1; level <= 40; level++) {
    const rng = new Rng(level)
    const s = start(level, rng)
    let rest = 0
    let events = step(s, 1 / 60, rng)
    while (!events.some((e) => e.kind === 'won' || e.kind === 'lost')) {
      rest -= 1 / 60
      if (rest <= 0) {
        // Set the switch in front of the train that will reach one first.
        const next = s.trains
          .filter((t) => t.to >= 0 && wayTo(s, t.to, t.hue) !== s.switches[t.to]!.side)
          .map((t) => ({ t, left: Math.hypot(s.switches[t.to]!.x - where(s, t).x, s.switches[t.to]!.y - where(s, t).y) }))
          .filter(({ t, left }) => !s.trains.some((o) => o !== t && o.to === t.to && Math.hypot(s.switches[o.to]!.x - where(s, o).x, s.switches[o.to]!.y - where(s, o).y) < left))
          .sort((a, b) => a.left - b.left)[0]
        if (next) {
          toggle(s, next.t.to)
          rest = 0.33
        }
      }
      events = step(s, 1 / 60, rng)
    }
    assert.equal(s.wrong, 0, `level ${level}`)
    assert.equal(s.home, s.total)
    trains += s.home
  }
  fact(`all ${trains} trains of levels 1 to 40 brought home with at most three taps a second`)
})

test('leaving the switches alone loses', () => {
  let lost = 0
  for (let level = 1; level <= 20; level++) {
    const rng = new Rng(level)
    const s = start(level, rng)
    let events = step(s, 1 / 60, rng)
    while (!events.some((e) => e.kind === 'won' || e.kind === 'lost')) events = step(s, 1 / 60, rng)
    if (s.wrong >= 3) lost++
  }
  assert.equal(lost, 20)
})

test('every station has its own colour and hangs under the first switch', () => {
  for (let level = 1; level <= 30; level++) {
    const s = start(level, new Rng(level))
    assert.equal(s.stations.length, stationsAt(level))
    assert.equal(s.switches.length, s.stations.length - 1)
    assert.equal(new Set(s.stations.map((x) => x.hue)).size, s.stations.length)
    for (const { hue } of s.stations) assert.notEqual(wayTo(s, 0, hue), null)
    for (const sw of s.switches) assert.ok(sw.y < 520)
  }
})
