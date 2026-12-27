import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { awake, COLS, distances, enter, FLOORS, KINDS, next, start, STEPS, towards, turn, type State, type Step } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('on 3000 floors, everything on the floor can be reached and nobody waits in the first room', () => {
  const rng = new Rng(7)
  const s = start(rng)
  for (let i = 0; i < 3000; i++) {
    enter(s, 1 + (i % FLOORS), rng)
    const far = distances(s.walls, s.at)
    assert.ok([...s.things.values()].filter((t) => t === 'stairs').length === 1)
    for (const cell of [...s.things.keys(), ...s.foes.map((f) => f.at)]) assert.ok(far[cell]! > 0)
    assert.ok(s.foes.every((f) => !awake(s, f)), 'nobody is awake on arrival')
    s.walls.forEach((wall, cell) => {
      // Column 4 and every fourth row are walls between rooms; an opening there is a door.
      if (wall || (cell % COLS !== 4 && Math.floor(cell / COLS) % 4 !== 3)) return
      const ways = STEPS.filter((dir) => next(cell, dir) >= 0 && !s.walls[next(cell, dir)])
      assert.ok(ways.length === 2, 'a door leads from one room to another')
    })
  }
})

/** Fights what is next to it, waits for what is two steps away, drinks when weak, collects what it sees, then takes the stairs. */
function plan(s: State): Step | null {
  const beside = STEPS.find((d) => s.foes.some((f) => f.at === next(s.at, d)))
  if (beside) return beside
  const far = distances(s.walls, s.at)
  if (s.foes.some((f) => awake(s, f) && far[f.at] === 2)) return null
  const seen = [...s.things].filter(([cell]) => s.seen[cell]).sort((a, b) => far[a[0]]! - far[b[0]]!)
  const wish = [
    ...seen.filter(([, t]) => t === 'potion' && s.hp < s.max - 3),
    ...seen.filter(([, t]) => t === 'sword' || t === 'armour' || t === 'gold'),
  ][0]?.[0]
  const edge = far.map((d, cell) => ({ d, cell })).filter(({ d, cell }) => d > 0 && s.seen[cell] && STEPS.some((dir) => next(cell, dir) >= 0 && !s.seen[next(cell, dir)])).sort((a, b) => a.d - b.d)[0]?.cell
  const stairs = seen.find(([, t]) => t === 'stairs')?.[0]
  // Look round the whole floor first while healthy; weak heroes leave at once.
  for (const goal of s.hp < 4 ? [wish, stairs, edge] : [wish, edge, stairs]) {
    const step = goal === undefined ? null : towards(s, goal)
    if (step) return step
  }
  return null
}

test('a simple hero wins some of the time: hard, but fair', () => {
  let won = 0
  const reached: number[] = []
  for (let seed = 1; seed <= 200; seed++) {
    const rng = new Rng(seed)
    const s = start(rng)
    while (!s.over && s.turns < 3000) turn(s, plan(s), rng)
    assert.ok(s.over, `run ${seed} ends`)
    if (s.over === 'won') won++
    reached.push(s.floor)
  }
  fact(`won ${won} of 200; mean floor ${(reached.reduce((a, b) => a + b) / 200).toFixed(1)}`)
  assert.ok(won >= 50 && won <= 150, `${won} of 200`)
})

test('waiting lets the others move, and a wall costs no turn', () => {
  const rng = new Rng(3)
  const s = start(rng)
  s.walls = s.walls.map((_, cell) => cell === 1)
  s.seen = s.seen.map(() => true)
  s.at = 0
  s.foes = [{ id: 0, kind: 'bones', at: 4 + COLS, hp: 3, ready: true }]
  assert.deepEqual(turn(s, 'right', rng).map((e) => e.kind), ['wall'])
  assert.equal(s.turns, 0)
  assert.deepEqual(turn(s, null, rng), [])
  assert.equal(s.foes[0]!.at, 3 + COLS)
})

test('bumping into a foe strikes it, and it strikes back', () => {
  const rng = new Rng(1)
  const s = start(rng)
  s.walls = s.walls.map(() => false)
  s.things.clear()
  s.at = COLS * 5 + 3
  s.foes = [{ id: 0, kind: 'bones', at: COLS * 5 + 4, hp: KINDS.bones.hp, ready: true }]
  s.seen = s.seen.map(() => true)
  const events = turn(s, 'right', rng)
  assert.deepEqual(events.map((e) => e.kind), ['strike', 'hurt'])
  assert.equal(s.foes[0]!.hp, KINDS.bones.hp - 1)
  assert.equal(s.hp, 8)
  assert.equal(s.at, COLS * 5 + 3)
})
