import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { card, choose, endTurn, FIRST, intent, play, playable, ROAD, start, type CardId, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

/** Blocks what is coming, else hits; knows nothing of the future. */
function turn(s: State, rng: Rng): void {
  for (;;) {
    const it = intent(s)
    const coming = Math.max(0, (it.hit ?? 0) * (it.times ?? 1) - s.block)
    const worth = (id: CardId): number => {
      const c = card(id)
      const hit = ((c.hit ?? 0) + (c.hit ? s.power : 0)) * (c.times ?? 1) + (c.bash ? s.block + s.power : 0)
      const ends = hit >= s.foe.hp + s.foe.block ? 100 : 0
      const guard = Math.min(coming, c.block ?? 0) * 1.25
      const later = (c.burn ?? 0) * 1.9 + (c.fan ? s.foe.burn * 1.4 : 0) + (c.power ?? 0) * (s.foe.hp > 25 ? 5 : 1) + (c.draw ?? 0) * 2.2 + (c.heal ?? 0) + (c.weak ? 5 : 0)
      return (ends + Math.max(0, hit - s.foe.block) + guard + later) / Math.max(0.5, c.cost)
    }
    const best = s.hand.map((id, i) => ({ i, v: playable(s, i) ? worth(id) : -1 })).sort((a, b) => b.v - a.v)[0]
    if (!best || best.v <= 0 || !play(s, best.i, rng) || s.phase !== 'play') break
  }
  if (s.phase === 'play') endTurn(s, rng)
}
const LIKES: CardId[] = ['twins', 'kindle', 'wildfire', 'blaze', 'ring', 'smoke', 'torch', 'wall', 'gust', 'warmth', 'comet', 'ember', 'bash', 'fan']

function run(seed: number, picks: boolean): State {
  const rng = new Rng(seed)
  const s = start(rng)
  for (let n = 0; s.phase !== 'won' && s.phase !== 'lost'; n++) {
    assert.ok(n < 3000)
    if (s.phase === 'reward') choose(s, picks ? s.offer.indexOf(LIKES.find((id) => s.offer.includes(id))!) : null, rng)
    else turn(s, rng)
  }
  return s
}

test('a simple player wins some runs; without new cards almost none', () => {
  const runs = Array.from({ length: 200 }, (_, i) => run(i + 1, true))
  const bare = Array.from({ length: 200 }, (_, i) => run(i + 1, false))
  const won = (list: State[]) => list.filter((s) => s.phase === 'won').length
  fact(`won ${won(runs)} of 200, mean fight ${(runs.reduce((a, s) => a + s.fight + 1, 0) / 200).toFixed(1)}; without new cards ${won(bare)}`)
  assert.ok(won(runs) >= 40 && won(runs) <= 150, `${won(runs)}`)
  assert.ok(won(bare) < won(runs) / 3)
})

test('no card is lost: hand and piles always add up to the deck', () => {
  const rng = new Rng(5)
  const s = start(rng)
  for (let i = 0; i < 400 && s.phase !== 'won' && s.phase !== 'lost'; i++) {
    if (s.phase === 'reward') choose(s, rng.int(3), rng)
    else if (rng.chance(0.7) && s.hand.some((_, k) => playable(s, k))) play(s, s.hand.findIndex((_, k) => playable(s, k)), rng)
    else endTurn(s, rng)
    if (s.phase !== 'play') continue
    const out = s.deck.filter((id) => card(id).once).length
    const piles = s.hand.length + s.draw.length + s.discard.length
    assert.ok(piles <= s.deck.length && piles >= s.deck.length - out)
  }
})

test('burn, block, weakness and power count as the cards say', () => {
  const rng = new Rng(1)
  const s = start(rng)
  assert.equal(s.deck.length, FIRST.length)
  assert.equal(ROAD.length, 9)
  s.hand = ['torch', 'smoke', 'kindle']
  play(s, 0, rng)
  assert.equal(s.foe.hp, 20)
  assert.equal(s.foe.burn, 3)
  play(s, 0, rng)
  assert.equal(intent(s).hit, 4, '6 less a quarter')
  play(s, 0, rng)
  assert.equal(playable(s, 0), false, 'no energy left')
  endTurn(s, rng)
  assert.equal(s.foe.hp, 17)
  assert.equal(s.foe.burn, 2)
  assert.equal(s.hp, 60, 'the block of 4 was enough')
  s.hand = ['spark']
  play(s, 0, rng)
  assert.equal(s.foe.hp, 17 - 8)
})
