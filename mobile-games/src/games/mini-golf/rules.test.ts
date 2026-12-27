import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { HOLES } from './holes.ts'
import { BALL, hole, holed, inPond, LIMIT, next, powerFor, reach, shoot, start, step, type State } from './rules.ts'
import { fact } from '../../shared/fact.ts'

const within = (x: number, y: number, shape: readonly number[]): boolean => {
  let odd = false
  for (let i = 0, j = shape.length - 2; i < shape.length; j = i, i += 2) {
    const [ax, ay, bx, by] = [shape[i]!, shape[i + 1]!, shape[j]!, shape[j + 1]!]
    if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) odd = !odd
  }
  return odd
}
const copy = (s: State): State => ({ ...s, from: { ...s.from }, strokes: [...s.strokes] })
function roll(s: State): State {
  for (let i = 0; s.rolling && i < 60 * 30; i++) step(s, 1 / 60)
  assert.equal(s.rolling, false, 'every ball comes to rest')
  return s
}

const SIZE = 12
/** Steps to the cup round all walls, for every 12-unit square: tells the search which resting places are good. */
function field(n: number): (x: number, y: number) => number {
  const at = HOLES[n]!
  const cols = 30
  const rows = 50
  const free = (c: number, r: number) => {
    const x = (c + 0.5) * SIZE
    const y = (r + 0.5) * SIZE
    return within(x, y, at.edge) && !at.blocks?.some((b) => within(x, y, b)) && !at.water?.some((b) => inPond(x, y, b)) && !at.bumpers?.some(([bx, by, br]) => Math.hypot(x - bx, y - by) < br)
  }
  const far = new Array<number>(cols * rows).fill(999)
  const from = Math.floor(at.cup[1] / SIZE) * cols + Math.floor(at.cup[0] / SIZE)
  far[from] = 0
  const queue = [from]
  for (let i = 0; i < queue.length; i++) {
    const c = queue[i]! % cols
    const r = Math.floor(queue[i]! / cols)
    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]] as const) {
      const to = (r + dy) * cols + c + dx
      if (c + dx < 0 || c + dx >= cols || r + dy < 0 || r + dy >= rows || far[to]! < 999 || !free(c + dx, r + dy)) continue
      far[to] = far[queue[i]!]! + 1
      queue.push(to)
    }
  }
  return (x, y) => far[Math.floor(y / SIZE) * cols + Math.floor(x / SIZE)] ?? 999
}

/** Tries many strokes from the best few resting places, stroke by stroke. */
function solve(n: number): number | null {
  const far = field(n)
  let open = [start(n)]
  for (let stroke = 1; stroke <= HOLES[n]!.par; stroke++) {
    const rested: State[] = []
    for (const s of open) for (let a = 0; a < 72; a++) for (let p = 1; p <= 7; p++) {
      const t = copy(s)
      shoot(t, (a / 72) * Math.PI * 2, p / 7)
      if (roll(t).in) return stroke
      if (t.strokes[n] === stroke) rested.push(t)
    }
    open = rested.sort((a, b) => far(a.x, a.y) - far(b.x, b.y)).filter((s, i, all) => !all.slice(0, i).some((t) => Math.hypot(s.x - t.x, s.y - t.y) < 16)).slice(0, 5)
  }
  return null
}

test('each of the nine holes can be finished within par', () => {
  const best = HOLES.map((_, n) => solve(n))
  fact(`strokes found: ${best.join(' ')}, par: ${HOLES.map((h) => h.par).join(' ')}`)
  best.forEach((strokes, n) => assert.ok(strokes !== null, `hole ${n + 1}`))
})

test('the ball never leaves the course, wherever it is hit', () => {
  const rng = new Rng(7)
  HOLES.forEach((at, n) => {
    for (let i = 0; i < 60; i++) {
      const s = start(n)
      while (!holed(s)) {
        shoot(s, rng.next() * Math.PI * 2, rng.next())
        for (let k = 0; s.rolling && k < 1800; k++) {
          step(s, 1 / 60)
          assert.ok(within(s.x, s.y, at.edge), `hole ${n + 1}: ${s.x} ${s.y}`)
          assert.ok(!at.blocks?.some((b) => within(s.x, s.y, b)), `hole ${n + 1}, in a block`)
        }
        assert.equal(s.rolling, false)
      }
      assert.ok(s.strokes[n]! <= LIMIT)
    }
  })
})

test('a tapped point is reached: power and distance agree', () => {
  for (const d of [40, 120, 300, 600]) assert.ok(Math.abs(reach(powerFor(d)) - d) < 1)
  const s = start(0)
  s.y = 520
  shoot(s, -Math.PI / 2, powerFor(200))
  roll(s)
  assert.ok(Math.abs(s.y - 320) < 8, `${s.y}`)
})

test('tees and cups stand free of walls, sand and water', () => {
  for (const s = start(); ; ) {
    const at = hole(s)
    for (const [x, y] of [at.tee, at.cup]) {
      for (const [dx, dy] of [[0, 0], [BALL + 3, 0], [-BALL - 3, 0], [0, BALL + 3], [0, -BALL - 3]] as const) {
        assert.ok(within(x + dx, y + dy, at.edge))
        assert.ok(!at.blocks?.some((b) => within(x + dx, y + dy, b)))
        assert.ok(!at.water?.some((b) => inPond(x + dx, y + dy, b)))
      }
    }
    if (!next(s)) break
  }
})
