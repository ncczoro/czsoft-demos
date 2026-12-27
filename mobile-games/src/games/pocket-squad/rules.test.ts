import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { buy, canJoin, fight, fresh, levelOf, nextRound, PRICE, rival, sell, shopWell, start, type Animal, type Line } from './rules.ts'
import { fact } from '../../shared/fact.ts'

test('a sensible shopper gets through ten rounds some of the time; one who never shops does not', () => {
  const run = (seed: number, shops: boolean) => {
    const rng = new Rng(seed)
    const s = start(rng)
    for (;;) {
      if (shops) shopWell(s, rng)
      const end = nextRound(s, fight(s.line, rival(s.round, rng)).result, rng)
      if (end) return { end, won: s.won }
    }
  }
  const runs = Array.from({ length: 200 }, (_, i) => run(i + 1, true))
  const won = runs.filter((r) => r.end === 'won').length
  fact(`${won} of 200 runs finished; ${(runs.reduce((a, r) => a + r.won, 0) / 200).toFixed(1)} fights won on average`)
  assert.ok(won >= 60 && won <= 170, `${won}`)
  assert.equal(run(1, false).end, 'lost')
})

const line = (...animals: (Animal | null)[]): Line => [...animals, ...Array<null>(5 - animals.length).fill(null)]

test('a fight is fair: the same lines draw, and swapping sides swaps the result', () => {
  const rng = new Rng(4)
  for (let i = 0; i < 300; i++) {
    const a = rival(1 + (i % 10), rng)
    const b = rival(1 + (i % 10), rng)
    assert.equal(fight(a, a).result, 0)
    assert.equal(fight(a, b).result + fight(b, a).result, 0)
    const { frames } = fight(a, b)
    assert.ok(frames.length < 80)
    for (const { teams } of frames.slice(-1)) assert.ok(teams.flat().every((x) => x.hp > 0))
  }
})

test('each animal does what its card says', () => {
  // The hedgehog hurts whoever stands in front when it goes.
  assert.equal(fight(line(fresh('hedgehog')), line({ ...fresh('frog'), hp: 4 })).result, 0)
  // The turtle takes one less.
  const shell = fight(line(fresh('turtle')), line({ ...fresh('frog'), hit: 2, hp: 3 })).frames
  assert.equal(shell.find((f) => f.beat.kind === 'clash')!.teams[0][0]!.hp, 3)
  // The duck cheers on the one in front.
  assert.deepEqual(fight(line(fresh('frog'), fresh('duck')), line(fresh('frog'))).frames[1]!.teams[0][0]!.hit, 3)
  // The bear gets angry.
  const angry = fight(line(fresh('bear')), line(fresh('frog'), fresh('frog'))).frames
  assert.equal(angry.find((f) => f.beat.kind === 'clash')!.teams[0][0]!.hit, 5)
})

test('copies join into higher levels, and level 3 is the end', () => {
  const rng = new Rng(1)
  const s = start(rng)
  s.coins = 99
  for (let i = 0; i < 6; i++) {
    s.shop = [fresh('bee')]
    assert.equal(buy(s, 0, 0, rng), true)
  }
  assert.equal(levelOf(s.line[0]!), 3)
  assert.equal(s.coins, 99 - 6 * PRICE)
  assert.equal(canJoin(s.line[0], fresh('bee')), false)
  assert.equal(sell(s, 0), true)
  assert.equal(s.coins, 99 - 18 + 3)
})
