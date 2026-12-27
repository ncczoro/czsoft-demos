import assert from 'node:assert/strict'
import test from 'node:test'
import { COUNT } from './puzzles.ts'
import { done, start, submit } from './rules.ts'
import { fact } from '../../shared/fact.ts'

/** Finds the places on the wheel that spell a word, each used once. */
function spell(pieces: readonly string[], word: readonly string[]): number[] {
  const used: number[] = []
  for (const piece of word) {
    const at = pieces.findIndex((p, i) => p === piece && !used.includes(i))
    assert.ok(at >= 0, `${word.join('')} needs ${piece}`)
    used.push(at)
  }
  return used
}

for (const lang of ['en', 'vi'] as const) {
  test(`${lang}: every word can be made from its wheel, and finding them all finishes the level`, () => {
    let [words, bonus] = [0, 0]
    for (let level = 1; level <= COUNT[lang]; level++) {
      const s = start(lang, level)
      words += s.words.length
      bonus += s.bonus.size
      assert.equal(s.pieces.length, 6)
      assert.ok(s.words.length >= 5 && s.words.length <= 8)
      for (const word of s.words) {
        assert.equal(submit(s, spell(s.pieces, word)), 'found')
        assert.equal(submit(s, spell(s.pieces, word)), 'again')
      }
      assert.ok(done(s))
      for (const word of s.bonus) assert.equal(submit(s, spell(s.pieces, lang === 'en' ? [...word] : word.split(' '))), 'bonus', word)
    }
    fact(`${lang === 'en' ? 'English' : 'Vietnamese'}: ${COUNT[lang]} wheels, ${words} words and ${bonus} bonus words`)
  })
}

test('the wheel never spells out its longest word', () => {
  for (let level = 1; level <= COUNT.en; level++) {
    const s = start('en', level)
    assert.notEqual(s.pieces.join(''), s.words.at(-1)!.join(''))
  }
})
