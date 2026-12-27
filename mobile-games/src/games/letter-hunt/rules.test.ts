import assert from 'node:assert/strict'
import test from 'node:test'
import { between, COLS, line, make, pick, ROWS, spell } from './rules.ts'
import { THEMES } from './themes.ts'
import { fact } from '../../shared/fact.ts'

test('both languages have the same number of themes, with eight words that fit the board', () => {
  assert.equal(THEMES.en.length, THEMES.vi.length)
  for (const lang of ['en', 'vi'] as const) {
    for (const [theme, list] of THEMES[lang]) {
      const names = list.split(lang === 'en' ? ' ' : '|')
      assert.equal(new Set(names).size, 8, theme)
      for (const name of names) assert.ok(spell(name).length >= 3 && spell(name).length <= 8, name)
    }
  }
})

test('every word lies on the board exactly once and can be picked, on levels 1 to 28', () => {
  for (const lang of ['en', 'vi'] as const) {
    for (let level = 1; level <= 28; level++) {
      const s = make(lang, level)
      assert.equal(s.letters.length, COLS * ROWS)
      assert.ok(s.letters.every((l) => l.length === 1))
      for (const w of s.words) {
        assert.equal(w.cells.map((c) => s.letters[c]).join(''), spell(w.name).join(''))
        const [a, b] = [w.cells[0]!, w.cells.at(-1)!]
        assert.deepEqual(between(a, b), w.cells)
        // Sliding from the last letter to the first works too.
        assert.equal(pick(s, between(b, a)), w)
      }
      assert.ok(s.words.every((w) => w.found))
    }
  }
  fact(`${THEMES.en.length} themes in each language; every word found on 56 boards, from either end`)
})

test('a crooked slide snaps to a straight line that stays on the board', () => {
  assert.deepEqual(between(0, 3 + COLS), [0, 1, 2, 3])
  assert.deepEqual(between(0, 2 + 3 * COLS), [0, COLS + 1, 2 * COLS + 2, 3 * COLS + 3])
  for (let a = 0; a < COLS * ROWS; a++) for (let b = 0; b < COLS * ROWS; b++) assert.ok(between(a, b).length >= 1)
  assert.equal(line(7, 0, 2), null)
})
