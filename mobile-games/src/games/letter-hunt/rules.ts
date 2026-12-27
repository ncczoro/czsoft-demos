import { Rng } from '../../engine/rng.ts'
import { THEMES } from './themes.ts'

export const COLS = 8
export const ROWS = 9
/** Right, down, the two diagonals, then the same four backwards. */
export const DIRS = [[1, 0], [0, 1], [1, 1], [1, -1], [-1, 0], [0, -1], [-1, -1], [-1, 1]] as const

export interface Hidden {
  /** As shown in the list, with spaces. */
  name: string
  cells: number[]
  found: boolean
}
export interface State {
  theme: string
  letters: string[]
  words: Hidden[]
}

/** Accented letters as single characters, spaces left out. */
export const spell = (name: string): string[] => [...name.normalize('NFC').toUpperCase().replaceAll(' ', '')]

/** Cells from one point in a straight line; null when the line leaves the board. */
export function line(from: number, dir: number, length: number): number[] | null {
  const [dx, dy] = DIRS[dir]!
  const x = from % COLS
  const y = Math.floor(from / COLS)
  const ex = x + dx * (length - 1)
  const ey = y + dy * (length - 1)
  if (ex < 0 || ey < 0 || ex >= COLS || ey >= ROWS) return null
  return Array.from({ length }, (_, i) => (y + dy * i) * COLS + x + dx * i)
}

/** The straight line from one cell towards another, snapped to the nearest of the eight directions. */
export function between(a: number, b: number): number[] {
  const dx = (b % COLS) - (a % COLS)
  const dy = Math.floor(b / COLS) - Math.floor(a / COLS)
  if (!dx && !dy) return [a]
  const angle = Math.atan2(dy, dx)
  const dir = DIRS.reduce((best, [x, y], i) => {
    const off = (d: number) => Math.abs(Math.atan2(Math.sin(angle - d), Math.cos(angle - d)))
    return off(Math.atan2(y, x)) < off(Math.atan2(DIRS[best]![1], DIRS[best]![0])) ? i : best
  }, 0)
  for (let length = Math.max(Math.abs(dx), Math.abs(dy)) + 1; length > 0; length--) {
    const cells = line(a, dir, length)
    if (cells) return cells
  }
  return [a]
}

export const reach = (level: number): number => (level < 4 ? 2 : level < 8 ? 4 : 8)

/** Words no one wants to find by accident, in ROT13 to keep this file clean. */
const RUDE = ['SHPX', 'FUVG', 'PHAG', 'QVPX', 'PBPX', 'CVFF', 'ENCR', 'ANMV'].map((w) => w.replace(/[A-Z]/g, (c) => String.fromCharCode(((c.charCodeAt(0) - 52) % 26) + 65)))
/** Every place where a word can be read, in any direction. */
function reads(letters: readonly string[], word: readonly string[]): number[][] {
  const out: number[][] = []
  for (let from = 0; from < COLS * ROWS; from++) {
    for (let dir = 0; dir < 8; dir++) {
      const cells = line(from, dir, word.length)
      if (cells?.every((c, i) => letters[c] === word[i])) out.push(cells)
    }
  }
  return out
}

export function make(lang: 'vi' | 'en', level: number): State {
  const [theme, list] = THEMES[lang][(level - 1) % THEMES[lang].length]!
  const names = list.split(lang === 'en' ? ' ' : '|')
  for (let seed = level * 700; ; seed++) {
    const rng = new Rng(seed)
    const letters = Array<string>(COLS * ROWS).fill('')
    const words: Hidden[] = []
    // Long words first: they have the fewest places to go.
    for (const name of [...names].sort((a, b) => b.length - a.length)) {
      const word = spell(name)
      const spots: { cells: number[]; shared: number }[] = []
      for (let from = 0; from < COLS * ROWS; from++) {
        for (let dir = 0; dir < reach(level); dir++) {
          const cells = line(from, dir, word.length)
          if (cells?.every((c, i) => !letters[c] || letters[c] === word[i])) spots.push({ cells, shared: cells.filter((c) => letters[c]).length })
        }
      }
      if (!spots.length) break
      // Crossing words are more fun: prefer places that share a letter.
      const crossing = spots.filter((s) => s.shared > 0 && s.shared < word.length)
      const { cells } = rng.pick(crossing.length && rng.chance(0.6) ? crossing : spots)
      cells.forEach((c, i) => (letters[c] = word[i]!))
      words.push({ name, cells, found: false })
    }
    if (words.length < names.length) continue
    // Fill the gaps with the theme's own letters, so odd letters give nothing away.
    const own = names.flatMap(spell)
    for (let i = 0; i < letters.length; i++) letters[i] ||= rng.pick(own)
    // Each word is there once only, and nothing rude has appeared.
    // (Part of a listed word is fine: a grape is a grape.)
    const slip = (cells: number[]) => !words.some((w) => cells.every((c) => w.cells.includes(c)))
    if (words.some((w) => reads(letters, spell(w.name)).length !== 1) || RUDE.some((w) => reads(letters, [...w]).some(slip))) continue
    return { theme, letters, words: names.map((name) => words.find((w) => w.name === name)!) }
  }
}

/** Marks the word that lies on these cells, read either way. */
export function pick(s: State, cells: readonly number[]): Hidden | null {
  const key = [...cells].sort((a, b) => a - b).join()
  const word = s.words.find((w) => !w.found && [...w.cells].sort((a, b) => a - b).join() === key)
  if (word) word.found = true
  return word ?? null
}
