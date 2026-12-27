import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { build, call, canBuild, COLS, LIGHTS, power, range, ROWS, sell, start, step, TOP, upgrade, upgradeCost, WAVES, type Light, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

const covered = (s: State, cell: number, kind: Light, level = 1) =>
  s.path.filter((p) => Math.hypot((p % COLS) - (cell % COLS), Math.floor(p / COLS) - Math.floor(cell / COLS)) <= range({ kind, level })).length

/** Buys whatever gives the most light on the way for its price. */
function shop(s: State): void {
  for (;;) {
    let best = { worth: 0, act: () => {} }
    const frosts = [...s.lamps.values()].filter((l) => l.kind === 'frost').length
    for (let cell = 0; cell < COLS * ROWS; cell++) {
      const lamp = s.lamps.get(cell)
      if (lamp && lamp.level < TOP && upgradeCost(lamp) <= s.coins) {
        const more = ((power({ kind: lamp.kind, level: lamp.level + 1 }) - power(lamp)) / LIGHTS[lamp.kind].rest) * covered(s, cell, lamp.kind, lamp.level)
        if (more / upgradeCost(lamp) > best.worth) best = { worth: more / upgradeCost(lamp), act: () => upgrade(s, cell) }
      }
      if (!canBuild(s, cell)) continue
      for (const kind of ['candle', 'beam', 'frost'] as const) {
        const { cost, rest } = LIGHTS[kind]
        if (cost > s.coins || (kind === 'frost' && frosts >= 2)) continue
        const worth = ((power({ kind, level: 1 }) / rest) * covered(s, cell, kind) * (kind === 'frost' ? 5 : 1)) / cost
        if (worth > best.worth) best = { worth, act: () => build(s, cell, kind) }
      }
    }
    if (!best.worth) return
    best.act()
  }
}

function play(level: number, buy: (s: State) => void): State {
  const rng = new Rng(level)
  const s = start(level)
  while (s.lives > 0 && (s.wave < WAVES || s.running)) {
    if (!s.running) {
      buy(s)
      call(s, rng)
    }
    step(s, 1 / 60)
  }
  return s
}

test('each way is a line of neighbours inside the map that never crosses itself', () => {
  for (let level = 1; level <= 3; level++) {
    const { path } = start(level)
    assert.equal(new Set(path).size, path.length)
    path.forEach((cell, i) => {
      assert.ok(cell >= 0 && cell < COLS * ROWS)
      if (!i) return
      const was = path[i - 1]!
      assert.equal(Math.abs((cell % COLS) - (was % COLS)) + Math.abs(Math.floor(cell / COLS) - Math.floor(was / COLS)), 1)
    })
  }
})

test('levels 1 to 9 can be won by sensible building, and none of them without it', () => {
  const built = Array.from({ length: 9 }, (_, i) => play(i + 1, shop))
  const idle = Array.from({ length: 9 }, (_, i) => play(i + 1, () => {}))
  fact(`lives left with lamps: ${built.map((s) => s.lives)}; waves reached without: ${idle.map((s) => s.wave)}`)
  assert.ok(built.every((s) => s.lives > 0), `${built.map((s) => s.lives)}`)
  assert.ok(built.some((s) => s.lives < 10), 'and it is not a walk in the park')
  assert.ok(idle.every((s) => s.lives === 0 && s.wave <= 3))
})

test('building costs coins, needs a free square, and selling gives back 70%', () => {
  const s = start(1)
  assert.equal(build(s, s.path[3]!, 'candle'), false)
  assert.equal(build(s, 0, 'candle'), true)
  assert.equal(s.coins, 90)
  assert.equal(build(s, 0, 'candle'), false)
  assert.equal(upgrade(s, 0), true)
  assert.equal(s.coins, 50)
  assert.equal(sell(s, 0), true)
  assert.equal(s.coins, 106)
})
