import { Rng } from '../../engine/rng.ts'
import { puzzle, type Puzzle } from './puzzles.ts'

export interface State extends Puzzle {
  found: boolean[]
  extra: string[]
  gap: string
}

export function start(lang: 'vi' | 'en', level: number): State {
  const p = puzzle(lang, level)
  // Short words first; the wheel is mixed, never spelling its own word.
  const words = [...p.words].sort((a, b) => a.length - b.length || a.join().localeCompare(b.join()))
  const gap = lang === 'en' ? '' : ' '
  const rng = new Rng(level * 17)
  const pieces = [...p.pieces]
  do rng.shuffle(pieces)
  while (words.some((w) => w.length > 3 && pieces.join(gap).includes(w.join(gap))))
  return { ...p, pieces, words, found: words.map(() => false), extra: [], gap }
}

/** Tries a word, given as places on the wheel. */
export function submit(s: State, places: readonly number[]): 'found' | 'again' | 'bonus' | 'no' {
  const word = places.map((i) => s.pieces[i]).join(s.gap)
  const at = s.words.findIndex((w) => w.join(s.gap) === word)
  if (at >= 0) {
    if (s.found[at]) return 'again'
    s.found[at] = true
    return 'found'
  }
  if (s.extra.includes(word)) return 'again'
  if (!s.bonus.has(word)) return 'no'
  s.extra.push(word)
  return 'bonus'
}
export const done = (s: State): boolean => s.found.every(Boolean)
