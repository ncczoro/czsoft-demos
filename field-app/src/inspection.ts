/** Answers to one checklist: what is missing before it can be sent, and a summary. Pure functions, no React. */
import type { Template } from './checklists.ts'

export type Result = 'pass' | 'fail' | 'na'
export interface Answer {
  result?: Result
  /** For readings: the number as typed, e.g. "3.5" or "-20". */
  value?: string
  note?: string
}
export type Answers = Record<string, Answer>

/** The number in a reading, accepting a comma as the decimal mark. NaN when it is not a number. */
export function reading(value: string | undefined): number {
  const s = (value ?? '').trim().replace(',', '.').replace('−', '-')
  return s === '' || !/^-?\d+(\.\d+)?$/.test(s) ? NaN : Number(s)
}

/** The result of an item: chosen for checks, worked out from the range for readings. */
export function resultOf(template: Template, itemId: string, answer: Answer | undefined): Result | undefined {
  const item = template.items.find((i) => i.id === itemId)
  if (!item || !answer) return undefined
  if (item.kind === 'check') return answer.result
  if (answer.result === 'na') return 'na'
  const n = reading(answer.value)
  if (Number.isNaN(n)) return undefined
  return n >= item.min && n <= item.max ? 'pass' : 'fail'
}

export type Problem = { itemId: string; why: 'unanswered' | 'note-needed' | 'not-a-number' }

/** What stops the checklist from being sent. A failed item needs a note saying what was found. */
export function problems(template: Template, answers: Answers): Problem[] {
  const out: Problem[] = []
  for (const item of template.items) {
    const answer = answers[item.id]
    if (item.kind === 'number' && answer?.result !== 'na' && answer?.value?.trim() && Number.isNaN(reading(answer.value))) {
      out.push({ itemId: item.id, why: 'not-a-number' })
      continue
    }
    const result = resultOf(template, item.id, answer)
    if (!result) out.push({ itemId: item.id, why: 'unanswered' })
    else if (result === 'fail' && !answer?.note?.trim()) out.push({ itemId: item.id, why: 'note-needed' })
  }
  return out
}

export function summary(template: Template, answers: Answers) {
  const results = template.items.map((i) => resultOf(template, i.id, answers[i.id]))
  const count = (r: Result) => results.filter((x) => x === r).length
  return { total: template.items.length, answered: results.filter(Boolean).length, pass: count('pass'), fail: count('fail'), na: count('na') }
}
