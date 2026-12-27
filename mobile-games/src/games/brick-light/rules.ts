import type { Rng } from '../../engine/rng.ts'

export const COLS = 9
export const BRICK_W = 38
export const BRICK_H = 20
export const LEFT = (360 - COLS * BRICK_W) / 2
export const TOP = 70
export const PADDLE_Y = 560
export const BALL_R = 7
export const WIDE = 74

/** Digits are hits needed, a hash is steel. Levels repeat with one more hit for each round. */
const LEVELS = [
  '......... .1111111. .1111111. .1111111. ....1....',
  '1.1.1.1.1 .1.1.1.1. 1.1.1.1.1 .1.1.1.1. 1.1.1.1.1',
  '....2.... ...212... ..21112.. .2111112. 211111112',
  '111...111 121...121 111...111 ......... ..11111.. ..12221.. ..11111..',
  '1#11111#1 1.......1 1.22222.1 1.2...2.1 1.22222.1 1.......1 111111111',
  '.2.....2. 212...212 111111111 .1111111. ..11111.. ...111... ....1....',
  '#1#1#1#1# 111111111 222222222 111111111 .........',
  '..22222.. .2.....2. 2..1.1..2 2.......2 2.1...1.2 2..111..2 .2.....2. ..22222..',
  '1111#1111 1....#..1 1.33.#..1 1.33....1 1......#1 1.#..33.1 1.#..33.1 111111111',
  '123454321 123454321 ......... 1#1#1#1#1 ......... 222222222',
]

export interface Brick {
  x: number
  y: number
  /** Hits left; 9 is steel and never breaks. */
  hits: number
  row: number
}
export interface Ball {
  x: number
  y: number
  vx: number
  vy: number
}
export type Gift = 'wide' | 'more' | 'slow'
export interface State {
  bricks: Brick[]
  balls: Ball[]
  /** The middle of the paddle. */
  x: number
  /** Waiting on the paddle for the first tap. */
  held: boolean
  gifts: { kind: Gift; x: number; y: number }[]
  wide: number
  slow: number
  lives: number
  score: number
  pace: number
}
export type Event = { kind: 'hit' | 'steel' | 'paddle' | 'wall' | 'lost'; x: number; y: number } | { kind: 'gift'; gift: Gift }

export function start(level: number): State {
  const more = Math.floor((level - 1) / LEVELS.length)
  const bricks = LEVELS[(level - 1) % LEVELS.length]!.split(' ').flatMap((line, row) =>
    [...line].flatMap((c, col) => (c === '.' ? [] : [{ x: LEFT + col * BRICK_W, y: TOP + row * (BRICK_H + 4), hits: c === '#' ? 9 : Math.min(8, Number(c) + more), row }])),
  )
  return { bricks, balls: [{ x: 180, y: PADDLE_Y - BALL_R, vx: 0, vy: 0 }], x: 180, held: true, gifts: [], wide: 0, slow: 0, lives: 3, score: 0, pace: 300 + Math.min(level, 20) * 7 }
}

export const width = (s: State): number => (s.wide > 0 ? WIDE * 1.55 : WIDE)
export const left = (s: State): number => s.bricks.filter((b) => b.hits < 9).length

export function launch(s: State): void {
  if (!s.held) return
  s.held = false
  aim(s.balls[0]!, 0.18, s.pace)
}

/** Sends a ball up at an angle from the vertical; never so flat that it would take ages to come down. */
function aim(ball: Ball, angle: number, speed: number): void {
  const a = Math.max(-1.05, Math.min(1.05, angle))
  ball.vx = Math.sin(a) * speed
  ball.vy = -Math.cos(a) * speed
}

export function step(s: State, dt: number, rng: Rng): Event[] {
  const out: Event[] = []
  s.wide = Math.max(0, s.wide - dt)
  s.slow = Math.max(0, s.slow - dt)
  const half = width(s) / 2
  s.x = Math.max(half + 4, Math.min(356 - half, s.x))
  if (s.held) {
    Object.assign(s.balls[0]!, { x: s.x, y: PADDLE_Y - BALL_R })
    return out
  }
  const speed = s.pace * (s.slow > 0 ? 0.7 : 1)
  // Small steps, so a fast ball cannot pass through a brick.
  const parts = Math.ceil((speed * dt) / 4)
  for (const ball of s.balls) {
    const now = Math.hypot(ball.vx, ball.vy) || 1
    ball.vx *= speed / now
    ball.vy *= speed / now
    for (let n = 0; n < parts; n++) {
      ball.x += (ball.vx * dt) / parts
      ball.y += (ball.vy * dt) / parts
      if ((ball.x < 6 + BALL_R && ball.vx < 0) || (ball.x > 354 - BALL_R && ball.vx > 0)) {
        ball.vx = -ball.vx
        out.push({ kind: 'wall', x: ball.x, y: ball.y })
      }
      if (ball.y < 46 + BALL_R && ball.vy < 0) {
        ball.vy = -ball.vy
        out.push({ kind: 'wall', x: ball.x, y: ball.y })
      }
      if (ball.vy > 0 && ball.y > PADDLE_Y - BALL_R && ball.y < PADDLE_Y + 8 && Math.abs(ball.x - s.x) < half + BALL_R) {
        // Where it meets the paddle decides where it goes. A little chance keeps it from repeating one path for ever.
        aim(ball, ((ball.x - s.x) / half) * 1 + rng.range(-0.04, 0.04), speed)
        out.push({ kind: 'paddle', x: ball.x, y: PADDLE_Y })
      }
      const hit = s.bricks.find((b) => {
        const dx = ball.x - Math.max(b.x, Math.min(ball.x, b.x + BRICK_W - 2))
        const dy = ball.y - Math.max(b.y, Math.min(ball.y, b.y + BRICK_H))
        return dx * dx + dy * dy < BALL_R * BALL_R
      })
      if (!hit) continue
      const dx = ball.x - (hit.x + BRICK_W / 2 - 1)
      const dy = ball.y - (hit.y + BRICK_H / 2)
      // The side with the smaller overlap is the one it came through.
      if (BRICK_W / 2 + BALL_R - Math.abs(dx) < BRICK_H / 2 + BALL_R - Math.abs(dy)) ball.vx = Math.abs(ball.vx) * Math.sign(dx || 1)
      else ball.vy = Math.abs(ball.vy) * Math.sign(dy || 1)
      if (hit.hits >= 9) {
        ball.vx += rng.range(-14, 14)
        out.push({ kind: 'steel', x: ball.x, y: ball.y })
        continue
      }
      hit.hits--
      s.score += 10
      out.push({ kind: 'hit', x: hit.x + BRICK_W / 2, y: hit.y + BRICK_H / 2 })
      if (hit.hits) continue
      s.bricks.splice(s.bricks.indexOf(hit), 1)
      if (rng.chance(0.13)) s.gifts.push({ kind: rng.pick(['wide', 'more', 'slow'] as const), x: hit.x + BRICK_W / 2, y: hit.y })
    }
    // Almost level: tip it, or it would bounce between the walls for ever.
    if (Math.abs(ball.vy) < speed * 0.22) ball.vy = speed * 0.22 * (Math.sign(ball.vy) || 1)
  }
  for (const gift of s.gifts) {
    gift.y += 135 * dt
    if (gift.y > PADDLE_Y - 10 && gift.y < PADDLE_Y + 20 && Math.abs(gift.x - s.x) < half + 14) {
      gift.y = 9999
      out.push({ kind: 'gift', gift: gift.kind })
      if (gift.kind === 'wide') s.wide = 14
      if (gift.kind === 'slow') s.slow = 10
      if (gift.kind === 'more') {
        const from = s.balls[0]!
        for (const turn of [-0.6, 0.6]) {
          const ball = { ...from }
          aim(ball, turn, speed)
          s.balls.push(ball)
        }
      }
    }
  }
  s.gifts = s.gifts.filter((g) => g.y < 660)
  s.balls = s.balls.filter((b) => b.y < 660)
  if (!s.balls.length) {
    s.lives--
    out.push({ kind: 'lost', x: s.x, y: 620 })
    s.held = true
    s.wide = s.slow = 0
    s.balls = [{ x: s.x, y: PADDLE_Y - BALL_R, vx: 0, vy: 0 }]
  }
  return out
}
