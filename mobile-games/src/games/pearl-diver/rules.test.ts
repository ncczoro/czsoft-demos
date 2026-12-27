import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { AIR, FLOOR, pace, start, step, SURFACE, worthAt, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

/** Dives for the shells between two depths, and turns back when the air is just enough times `margin`. */
function day(seed: number, margin: number, from: number, to: number): State {
  const s = start(new Rng(seed))
  let home = false
  for (let i = 0; !s.over && i < 60 * 600; i++) {
    if (s.y <= SURFACE + 1) home = s.air < AIR
    const up = (s.y - SURFACE) / pace(s)
    if (s.air < up * margin + 1.2) home = true
    const wanted = s.shells.filter((shell) => shell.y >= from && shell.y <= to)
    const goal = (wanted.length ? wanted : [...s.shells]).sort((a, b) => Math.hypot(a.x - s.x, a.y - s.y) - Math.hypot(b.x - s.x, b.y - s.y))[0]
    let dx = home || !goal ? 0 : goal.x - s.x
    let dy = home || !goal ? -1 : goal.y - s.y
    const jelly = s.jellies.find((j) => Math.hypot(j.x - s.x, j.y - s.y) < 62)
    const long = Math.hypot(dx, dy) || 1
    dx /= long
    dy /= long
    if (jelly) dx += Math.sign(s.x - jelly.x || 1) * 1.4
    const all = Math.max(1, Math.hypot(dx, dy))
    step(s, 1 / 60, dx / all, dy / all)
  }
  assert.ok(s.over, `day ${seed} ends`)
  return s
}
const mean = (margin: number, from: number, to: number) => Array.from({ length: 12 }, (_, i) => day(i + 1, margin, from, to).banked).reduce((a, b) => a + b) / 12

test('deeper pays, but only for those who turn back in time', () => {
  const shallow = mean(1.35, 0, 700)
  const deep = mean(1.35, 700, FLOOR)
  const greedy = mean(0.3, 700, FLOOR)
  fact(`mean pearls banked: shallow ${shallow.toFixed(0)}, deep ${deep.toFixed(0)}, never turning back ${greedy.toFixed(0)}`)
  assert.ok(deep > shallow * 1.2)
  assert.ok(greedy < shallow / 2)
})

test('a diver with an empty bag can reach the floor and come back on one tank', () => {
  const s = start(new Rng(2))
  s.jellies = []
  s.shells = []
  s.vents = []
  while (s.y < FLOOR - 15) step(s, 1 / 60, 0, 1)
  while (s.y > SURFACE + 1) step(s, 1 / 60, 0, -1)
  assert.ok(s.air > 0)
  assert.equal(s.dive, 2)
})

test('each pearl in the bag makes the diver slower, down to a floor', () => {
  const s = start(new Rng(1))
  const free = pace(s)
  s.bag = [10]
  assert.ok(pace(s) < free)
  s.bag = Array<number>(40).fill(10)
  assert.ok(pace(s) > 60)
  assert.ok(worthAt(1500) > worthAt(300))
})
