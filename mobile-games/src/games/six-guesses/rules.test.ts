import assert from 'node:assert/strict'
import test from 'node:test'
import { check, daily, known, LENGTH, plain } from './rules.ts'
import { WORDS } from './words.ts'
import { fact } from '../../shared/fact.ts'

test('a letter is marked no more often than the word has it', () => {
  assert.deepEqual(check('APPLE', 'PAPER'), [1, 1, 2, 1, 0])
  assert.deepEqual(check('CRANE', 'EERIE'), [0, 0, 1, 0, 2])
  assert.deepEqual(check('CAPHE', 'CAPHE'), [2, 2, 2, 2, 2])
})

test('every answer has five letters A to Z once accents and spaces are taken away, and none repeats', () => {
  for (const lang of ['en', 'vi'] as const) {
    const typed = WORDS[lang].map(plain)
    for (const [i, w] of typed.entries()) assert.match(w, new RegExp(`^[A-Z]{${LENGTH}}$`), WORDS[lang][i])
    assert.equal(new Set(typed).size, typed.length)
  }
  assert.equal(plain('đá quý'), 'DAQUY')
  fact(`${WORDS.en.length} English and ${WORDS.vi.length} Vietnamese answers`)
})

test('the daily word does not repeat until the whole list has been used', () => {
  for (const lang of ['en', 'vi'] as const) {
    const n = WORDS[lang].length
    assert.equal(new Set(Array.from({ length: n }, (_, d) => daily(lang, 20_000 + d))).size, n)
  }
})

test('the keyboard keeps the best mark of each letter', () => {
  const marks = known('APPLE', ['PAPER', 'APRON'])
  assert.equal(marks.get('A'), 2)
  assert.equal(marks.get('P'), 2)
  assert.equal(marks.get('E'), 1)
  assert.equal(marks.get('R'), 0)
})
