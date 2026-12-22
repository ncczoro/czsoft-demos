/** Compares a reading with the true values, for the evaluation in scripts/eval.ts. */
import { fold, type Receipt } from './receipt.ts'

/** Names match when they are the same once accents, case and punctuation are ignored. */
export const sameName = (a: string, b: string) => fold(a) === fold(b)
const sameCode = (a: string, b: string) => fold(a).replace(/ /g, '') === fold(b).replace(/ /g, '')

export const FIELDS = ['merchant', 'number', 'date', 'time', 'payment', 'subtotal', 'discount', 'vat', 'vatAdded', 'total'] as const
export type Field = (typeof FIELDS)[number]
export const MONEY: Field[] = ['subtotal', 'discount', 'vat', 'vatAdded', 'total']

export interface Score {
  fields: Record<Field, boolean>
  /** Lines in the truth, and how many the reading got fully right (name, qty, unit price and amount). */
  lines: number
  linesRight: number
  /** Lines whose four values are right ignoring the name. */
  lineNumbersRight: number
  /** Every amount on the receipt (lines and totals) is right and no line is missing or extra. */
  numbersRight: boolean
  /** Everything is right. */
  allRight: boolean
  /** Names (shop and lines) and how many have every accent right, compared exactly. */
  names: number
  namesExact: number
  /** Short descriptions of what was wrong, for reading by a person. */
  misses: string[]
}

export function score(truth: Receipt, got: Receipt): Score {
  const fields = {} as Record<Field, boolean>
  const misses: string[] = []
  for (const f of FIELDS) {
    const [t, g] = [truth[f], got[f]]
    fields[f] = f === 'merchant' ? sameName(String(t), String(g)) : f === 'number' ? sameCode(String(t), String(g)) : t === g
    if (!fields[f]) misses.push(`${f}: ${JSON.stringify(g)} (true ${JSON.stringify(t)})`)
  }
  let linesRight = 0
  let lineNumbersRight = 0
  truth.items.forEach((t, i) => {
    const g = got.items[i]
    const numbers = !!g && g.qty === t.qty && g.unitPrice === t.unitPrice && g.amount === t.amount
    const name = !!g && sameName(g.name, t.name)
    if (numbers) lineNumbersRight++
    if (numbers && name) linesRight++
    else if (!g) misses.push(`line ${i + 1} missing: ${t.name}`)
    else
      misses.push(
        `line ${i + 1}: ${g.name} ${g.qty} × ${g.unitPrice} = ${g.amount} (true ${t.name} ${t.qty} × ${t.unitPrice} = ${t.amount})`,
      )
  })
  const exact = (a: string, b?: string) => b !== undefined && a.normalize('NFC') === b.normalize('NFC')
  const namesExact = [exact(truth.merchant, got.merchant), ...truth.items.map((t, i) => exact(t.name, got.items[i]?.name))].filter(Boolean).length
  if (got.items.length > truth.items.length) misses.push(`${got.items.length - truth.items.length} extra line(s)`)
  const numbersRight =
    MONEY.every((f) => fields[f]) && lineNumbersRight === truth.items.length && got.items.length === truth.items.length
  return {
    fields,
    lines: truth.items.length,
    linesRight,
    lineNumbersRight,
    numbersRight,
    allRight: numbersRight && FIELDS.every((f) => fields[f]) && linesRight === truth.items.length,
    names: truth.items.length + 1,
    namesExact,
    misses,
  }
}
