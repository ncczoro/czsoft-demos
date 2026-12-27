import type { Rng } from '../../engine/rng.ts'

export interface Sum {
  text: string
  answer: number
  choices: number[]
  /** Where the answer stands among the choices. */
  at: number
}
export const LEVELS = 10
/** One level up for every three right answers. */
export const levelOf = (right: number): number => Math.min(LEVELS, 1 + Math.floor(right / 3))

interface Draft {
  text: string
  answer: number
  /** What people get who slip: the wrong sign, a neighbour in the times table, a forgotten carry. */
  slips: number[]
}

function plus(level: number, rng: Rng): Draft {
  const top = 8 + level * 11
  const a = rng.int(top) + 2
  const b = rng.int(top) + 2
  const kind = rng.int(level < 3 ? 2 : level < 6 ? 3 : 4)
  if (kind === 0) return { text: `${a} + ${b}`, answer: a + b, slips: [a + b - 10, a + b + 10, a + b + 1, Math.abs(a - b)] }
  if (kind === 1) return { text: `${a + b} − ${a}`, answer: b, slips: [b + 10, b - 10, b + 1, b - 1] }
  if (kind === 2) return { text: `${a} + ? = ${a + b}`, answer: b, slips: [b + 10, b - 1, b - 10, a + b + a] }
  const c = 1 + rng.int(Math.min(20, a + b - 1))
  return { text: `${a} + ${b} − ${c}`, answer: a + b - c, slips: [a + b + c, a + b - c + 10, a + b - c - 1, a + b - c - 10] }
}
function times(level: number, rng: Rng): Draft {
  const top = Math.min(12, 3 + level)
  const a = 2 + rng.int(top - 1)
  const b = 2 + rng.int(Math.max(2, Math.min(10, top + 1)) - 1)
  const kind = rng.int(level < 3 ? 1 : level < 7 ? 2 : 3)
  if (kind === 0) return { text: `${a} × ${b}`, answer: a * b, slips: [a * (b + 1), a * (b - 1), (a + 1) * b, a + b] }
  if (kind === 1) return { text: `${a * b} ÷ ${a}`, answer: b, slips: [b + 1, b - 1, a, b + 2] }
  const c = 1 + rng.int(9)
  return { text: `${a} × ${b} + ${c}`, answer: a * b + c, slips: [a * (b + c), a * b - c, a * (b + 1) + c, a * (b - 1) + c] }
}

export function ask(right: number, mode: number, rng: Rng, before = ''): Sum {
  const level = levelOf(right)
  let draft: Draft
  do draft = (mode === 0 || (mode === 2 && rng.chance(0.5)) ? plus : times)(level, rng)
  while (draft.text === before)
  const wrong = new Set<number>()
  for (const n of [...rng.shuffle(draft.slips), draft.answer + 2, draft.answer + 3, draft.answer + 5, draft.answer + 7]) {
    if (wrong.size < 3 && n >= 0 && n !== draft.answer) wrong.add(n)
  }
  const choices = rng.shuffle([draft.answer, ...wrong])
  return { text: draft.text, answer: draft.answer, choices, at: choices.indexOf(draft.answer) }
}
