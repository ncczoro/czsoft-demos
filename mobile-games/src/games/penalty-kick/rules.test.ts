import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { EASY, flight, goals, HARD, keeper, kicker, KICKS, outcome, record, start, winner, ZONES, zoneAt, type Skill, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

/** Shots at zones chosen by `choose`, kicked near the right moment. */
function scored(skill: Skill, choose: (n: number, rng: Rng) => number, rng: Rng): number {
  let good = 0
  let n = 0
  for (let match = 0; match < 400; match++) {
    const past: number[] = []
    for (let i = 0; i < KICKS; i++, n++) {
      const zone = choose(i, rng)
      const at = ZONES[zone]!
      const ball = flight({ x: at.x + ((zone % 3) - 1) * 14, y: at.y }, rng.next() * 0.35, rng)
      if (outcome(ball, keeper(past, skill, rng)) === 'goal') good++
      past.push(zoneAt(ball))
    }
  }
  return good / n
}
test('the keeper learns: mixing corners scores more than always the same one', () => {
  const rng = new Rng(3)
  const corners = [0, 2, 3, 5]
  for (const [name, skill] of [['easy', EASY], ['hard', HARD]] as const) {
    const mixed = scored(skill, () => rng.pick(corners), rng)
    const same = scored(skill, () => 3, rng)
    fact(`${name}: mixed corners ${(mixed * 100).toFixed(0)}%, always one corner ${(same * 100).toFixed(0)}%`)
    assert.ok(mixed > same + (skill === HARD ? 0.15 : 0.05), `${mixed} ${same}`)
    assert.ok(mixed > 0.6 && mixed < 0.95)
  }
})

test('watching the kicker pays: diving where he leans saves more than guessing', () => {
  const rng = new Rng(4)
  const rate = (skill: Skill, watch: boolean) => {
    let saved = 0
    for (let i = 0; i < 4000; i++) {
      const k = kicker([], skill, rng)
      const zone = watch ? k.side + 1 + (rng.chance(0.5) ? 3 : 0) : rng.int(6)
      if (outcome(k.ball, zone) !== 'goal') saved++
    }
    return saved / 4000
  }
  for (const skill of [EASY, HARD]) assert.ok(rate(skill, true) > rate(skill, false) + 0.08)
})

test('a careful player wins more than half against easy, and less against hard', () => {
  const rng = new Rng(5)
  const won = (skill: Skill) => {
    let n = 0
    for (let i = 0; i < 600; i++) {
      const s = start()
      while (winner(s) === null) {
        assert.ok(s.marks[0].length < 60)
        if (!s.turn) {
          const zone = rng.pick([0, 2, 3, 5])
          const at = ZONES[zone]!
          const ball = flight({ x: at.x + ((zone % 3) - 1) * 14, y: at.y }, rng.next() * 0.35, rng)
          record(s, outcome(ball, keeper(s.kicked, skill, rng)) === 'goal', zoneAt(ball))
        } else {
          const k = kicker(s.dived, skill, rng)
          const zone = k.side + 1 + (rng.chance(0.5) ? 3 : 0)
          record(s, outcome(k.ball, zone) === 'goal', zone)
        }
      }
      if (winner(s) === 0) n++
    }
    return n / 600
  }
  const [easy, hard] = [won(EASY), won(HARD)]
  fact(`matches won: easy ${(easy * 100).toFixed(0)}%, hard ${(hard * 100).toFixed(0)}%`)
  assert.ok(easy > 0.55 && easy < 0.9, `${easy}`)
  assert.ok(hard > 0.25 && hard < easy, `${hard}`)
})

test('the match stops when the lead cannot be caught, and goes on after a draw', () => {
  const s: State = start()
  const kick = (a: boolean, b: boolean) => (record(s, a, 0), record(s, b, 0))
  kick(true, false)
  kick(true, false)
  assert.equal(winner(s), null)
  record(s, true, 0)
  assert.equal(winner(s), null, 'three behind with four kicks left')
  record(s, false, 0)
  assert.equal(winner(s), 0, 'three behind with two kicks left')
  const d = start()
  for (let i = 0; i < 10; i++) record(d, true, 0)
  assert.equal(winner(d), null)
  record(d, true, 0)
  assert.equal(winner(d), null, 'the other side still has its kick')
  record(d, false, 0)
  assert.equal(winner(d), 0)
  assert.equal(goals(d, 0), 6)
})
