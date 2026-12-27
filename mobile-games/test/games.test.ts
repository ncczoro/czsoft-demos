import assert from 'node:assert/strict'
import test from 'node:test'
import { GAMES } from '../src/games/index.ts'
import { Rng, type Lang } from '../src/engine/index.ts'
import { sit } from './table.ts'

const KEYS = ['left', 'right', 'up', 'down', 'ok', 'ok', 'back', 'h', '1', '5', 'a', 'n']

/** The shape of a game's words: keys, lists and lengths, without the words. */
const shape = (value: unknown): unknown =>
  Array.isArray(value) ? value.map(shape) : value && typeof value === 'object' ? Object.fromEntries(Object.entries(value).map(([k, v]) => [k, shape(v)])) : typeof value

for (const [id, load] of Object.entries(GAMES)) {
  test(id, async (t) => {
    const def = (await load()).default

    await t.test('has the same words in both languages, and a short explanation', () => {
      assert.equal(def.id, id)
      assert.match(def.bg, /^#[0-9a-f]{6}$/)
      const { vi, en } = def.text
      assert.deepEqual(Object.keys(vi), Object.keys(en))
      assert.deepEqual(shape(vi.options), shape(en.options))
      assert.notEqual(vi.title, en.title)
      for (const text of [vi, en]) {
        assert.ok(text.title.length <= 28, text.title)
        assert.ok(text.how.length >= 1 && text.how.length <= 3)
        for (const line of text.how) assert.ok(line.length <= 110, line)
      }
    })

    await t.test('survives 40 seconds of random taps, drags and keys in every mode', () => {
      const modes = Math.max(1, def.text.en.options?.length ?? 1)
      for (let n = 0; n < Math.max(4, modes * 2); n++) {
        const rng = new Rng(n + 1)
        const table = sit(def, { lang: (['en', 'vi'] as Lang[])[n % 2], option: n % modes, level: 1 + n * 4, seed: n + 1, reduced: n % 4 === 3 })
        for (let i = 0; i < 100 && !table.result; i++) {
          const [x, y] = [rng.range(0, 360), rng.range(0, 640)]
          const kind = rng.int(10)
          if (kind < 5) table.tap(x, y)
          else if (kind < 7) table.drag(x, y, rng.range(0, 360), rng.range(0, 640))
          else table.key(rng.pick(KEYS))
          table.wait(rng.range(0.02, 0.8))
        }
        table.wait(1)
        assert.ok(table.hud.length > 0, 'shows its numbers')
      }
    })
  })
}
