import assert from 'node:assert/strict'
import test from 'node:test'
import { Pen } from '../../engine/index.ts'
import { Rng } from '../../engine/rng.ts'
import { FLAGS, type Flag } from './flags.ts'
import { ask } from './rules.ts'
import { fact } from '../../shared/fact.ts'

/** Draws a flag on a recorder and returns the calls as text. */
function trace(flag: Flag): string {
  const calls: string[] = []
  const c = new Proxy({} as Record<string, unknown>, {
    get: (_, name: string) => (...args: unknown[]) => void calls.push(`${name}(${args.map((a) => (typeof a === 'number' ? a.toFixed(1) : a)).join()})`),
    set: (_, name: string, value) => (calls.push(`${name}=${value}`), true),
  })
  flag.draw(new Pen(c as unknown as CanvasRenderingContext2D, 1), 150, 100)
  return calls.join(' ')
}

test('names are unique, look-alikes exist, and no two flags are drawn the same', () => {
  assert.equal(new Set(FLAGS.map((f) => f.en)).size, FLAGS.length)
  assert.equal(new Set(FLAGS.map((f) => f.vi)).size, FLAGS.length)
  assert.equal(new Set(FLAGS.map(trace)).size, FLAGS.length)
  for (const f of FLAGS) if (f.like) assert.ok(FLAGS.some((o) => o.en === f.like), `${f.en} → ${f.like}`)
  assert.ok(FLAGS.length >= 50)
  fact(`${FLAGS.length} flags drawn in code; ${FLAGS.filter((f) => f.like).length} of them always meet their look-alike`)
})

test('every question has four different flags and contains the look-alike', () => {
  const rng = new Rng(3)
  const seen = new Set<Flag>()
  for (let n = 0; n < 300; n++) {
    const q = ask(n, rng, seen)
    assert.equal(new Set(q.choices).size, 4)
    assert.equal(q.choices[q.answer], q.flag)
    if (q.flag.like) assert.ok(q.choices.some((f) => f.en === q.flag.like))
  }
})
