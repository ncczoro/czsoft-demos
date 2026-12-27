import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { launch, left, start, step, width } from './rules.ts'
import { fact, span } from '../../shared/fact.ts'

test('levels 1 to 12 can be cleared by keeping the paddle under the ball: the ball never gets stuck', () => {
  const seconds: number[] = []
  for (let level = 1; level <= 12; level++) {
    const rng = new Rng(level)
    const s = start(level)
    launch(s)
    let steps = 0
    while (left(s) && s.lives === 3 && steps < 60 * 60 * 12) {
      const low = s.balls.filter((b) => b.vy > 0).sort((a, b) => b.y - a.y)[0]
      // Aim a little off centre, towards the bricks that are left.
      const goal = s.bricks.filter((b) => b.hits < 9)[steps % 3 ? 0 : Math.floor(s.bricks.length / 2)] ?? s.bricks[0]!
      if (low) s.x = low.x - Math.max(-0.7, Math.min(0.7, (goal.x - low.x) / 260)) * (width(s) / 2)
      step(s, 1 / 60, rng)
      steps++
    }
    assert.equal(left(s), 0, `level ${level}: ${left(s)} left after ${Math.round(steps / 60)} s, ${s.lives} lives`)
    seconds.push(Math.round(steps / 60))
  }
  fact(`12 levels cleared without losing a ball, in ${span(seconds)} s each`)
})

test('a ball that is missed costs a life and waits on the paddle again', () => {
  const s = start(1)
  const rng = new Rng(1)
  launch(s)
  s.balls[0]!.vy = 400
  s.balls[0]!.y = 600
  while (!s.held) step(s, 1 / 60, rng)
  assert.equal(s.lives, 2)
  assert.equal(s.balls.length, 1)
})

test('steel never breaks and does not count as left', () => {
  const s = start(7)
  const steel = s.bricks.filter((b) => b.hits === 9).length
  assert.equal(steel, 5)
  assert.equal(left(s), s.bricks.length - steel)
})
