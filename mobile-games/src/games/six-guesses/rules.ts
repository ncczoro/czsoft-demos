import type { Rng } from '../../engine/rng.ts'
import { WORDS } from './words.ts'

export const LENGTH = 5
export const TRIES = 6
/** 0 not in the word, 1 in another place, 2 right. */
export type Mark = 0 | 1 | 2

/** The letters that are typed: no accents, no spaces, đ as d. */
export const plain = (text: string): string => text.normalize('NFD').replace(/[\u0300-\u036f ]/g, '').replace(/đ/gi, 'd').toUpperCase()

/** Marks a guess. A letter guessed twice is only marked twice if the word has it twice. */
export function check(answer: string, guess: string): Mark[] {
  const marks: Mark[] = [...guess].map((c, i) => (answer[i] === c ? 2 : 0))
  const rest = [...answer].filter((_, i) => marks[i] !== 2)
  return marks.map((mark, i) => {
    if (mark) return mark
    const at = rest.indexOf(guess[i]!)
    if (at < 0) return 0
    rest.splice(at, 1)
    return 1
  })
}

/** The best mark each letter has had so far, for the keyboard. */
export function known(answer: string, guesses: readonly string[]): Map<string, Mark> {
  const out = new Map<string, Mark>()
  for (const guess of guesses) check(answer, guess).forEach((mark, i) => out.set(guess[i]!, Math.max(mark, out.get(guess[i]!) ?? 0) as Mark))
  return out
}

/** The word of a day is the same everywhere. A stride that shares no factor with the list visits every word once. */
export function daily(lang: 'vi' | 'en', day: number): string {
  const list = WORDS[lang]
  return list[(((day * 89 + 31) % list.length) + list.length) % list.length]!
}
export const any = (lang: 'vi' | 'en', rng: Rng): string => rng.pick(WORDS[lang])
