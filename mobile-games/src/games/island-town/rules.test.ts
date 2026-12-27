import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { best, build, canBuild, DECK, done, HAND, SIZE, start, worth, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

function finish(s: State, choose: (s: State) => { i: number; cell: number }): number {
  let built = 0
  while (!done(s)) {
    const { i, cell } = choose(s)
    assert.notEqual(build(s, i, cell), null)
    built++
  }
  assert.equal(built, DECK)
  return s.score
}

test('the target can be reached on 300 islands; placing at random reaches it almost never', () => {
  let lucky = 0
  for (let seed = 1; seed <= 300; seed++) {
    const s = start(new Rng(seed))
    assert.equal(s.hand.length, HAND)
    assert.ok(s.target > 60, `island ${seed}: ${s.target}`)
    assert.ok(finish(s, best) >= s.target)
    const rng = new Rng(seed)
    const r = start(new Rng(seed))
    if (finish(r, (x) => ({ i: rng.int(x.hand.length), cell: rng.pick(x.land.flatMap((_, c) => (canBuild(x, c) ? [c] : []))) })) >= r.target) lucky++
  }
  assert.ok(lucky <= 3, `${lucky} of 300`)
  fact(`the best place each time reached the target on 300 of 300 islands, random places on ${lucky}`)
})

test('an island is one piece of land', () => {
  for (let seed = 1; seed <= 200; seed++) {
    const { land } = start(new Rng(seed))
    const first = land.findIndex((l) => l !== 'sea')
    const seen = new Set([first])
    for (const cell of seen) for (const n of [cell - SIZE, cell + SIZE, cell % SIZE ? cell - 1 : -1, cell % SIZE < SIZE - 1 ? cell + 1 : -1]) if (land[n] && land[n] !== 'sea') seen.add(n)
    assert.equal(seen.size, 27)
  }
})

test('neighbours count in all eight directions', () => {
  const s = start(new Rng(1))
  s.land.fill('rock')
  s.built.fill(null)
  s.built[0] = 'house'
  s.built[2] = 'park'
  s.built[8] = 'mill'
  assert.equal(worth(s, 'house', 7), 1 + 1 + 2 - 2)
  assert.equal(canBuild(s, 0), false)
  assert.equal(build(s, 0, 0), null)
})
