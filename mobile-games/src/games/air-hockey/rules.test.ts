import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { aim, B, EASY, HARD, L, MALLET, MID, mind, PUCK, R, start, step, T, think, winner, type Skill } from './rules.ts'
import { fact } from '../../shared/fact.ts'

function play(seed: number, skills: [Skill, Skill]): { side: 0 | 1 | null; seconds: number; score: [number, number] } {
  const rng = new Rng(seed)
  const s = start()
  const minds = [mind(0), mind(1)]
  let n = 0
  for (; winner(s) === null && n < 60 * 600; n++) {
    for (const side of [0, 1] as const) think(s, side, skills[side], minds[side]!, 1 / 60, rng)
    step(s, 1 / 60, [skills[0].speed, skills[1].speed])
  }
  return { side: winner(s), seconds: n / 60, score: s.score }
}

test('the hard computer beats the easy one, from either end', () => {
  let won = 0
  let seconds = 0
  for (let i = 0; i < 20; i++) {
    const strong = (i % 2) as 0 | 1
    const g = play(i + 1, strong ? [EASY, HARD] : [HARD, EASY])
    if (g.side === strong) won++
    seconds += g.seconds
  }
  fact(`hard won ${won} of 20, a match takes ${(seconds / 20).toFixed(0)} s`)
  assert.ok(won >= 17, `${won}`)
  assert.ok(seconds / 20 < 180)
})

test('two equal computers share the wins, so neither end is better', () => {
  let bottom = 0
  let top = 0
  for (let i = 0; i < 40; i++) {
    const { side } = play(i + 100, [HARD, HARD])
    if (side === 0) bottom++
    else if (side === 1) top++
  }
  assert.ok(bottom >= 11 && top >= 11, `${bottom} and ${top} of 40`)
})

test('the puck stays on the table and mallets on their half, however wildly they move', () => {
  const rng = new Rng(9)
  const s = start()
  let goals = 0
  for (let n = 0; n < 60_000; n++) {
    if (n % 7 === 0) for (const side of [0, 1] as const) aim(s, side, rng.range(-50, 410), rng.range(-50, 700))
    for (const e of step(s, 1 / 60, [4000, 4000])) if (e.kind === 'goal') goals++
    const { puck, mallets } = s
    assert.ok(Number.isFinite(puck.x + puck.y + puck.vx + puck.vy))
    assert.ok(puck.x >= L + PUCK - 0.01 && puck.x <= R - PUCK + 0.01, `x ${puck.x}`)
    assert.ok(puck.y >= T - PUCK - 16 && puck.y <= B + PUCK + 16, `y ${puck.y}`)
    // A trapped puck may push a mallet a little over the line, never far.
    assert.ok(mallets[0].y >= MID - 2 && mallets[1].y <= MID + 2)
    assert.ok(mallets[0].x > L + MALLET - 50 && mallets[0].x < R - MALLET + 50)
  }
  assert.ok(goals > 20, `${goals}`)
})
