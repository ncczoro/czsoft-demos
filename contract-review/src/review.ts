/**
 * Reviews one contract: the model fills the schema with a value and a quote for each term, code checks that each
 * quote really is in the contract, and the company checklist runs on the values.
 */
import { type Flag, checklist } from './checklist.ts'
import { DESCRIPTIONS, FIELD_NAMES, type FieldName, type Fields, SCHEMA, TOPICS } from './fields.ts'

export interface Extracted {
  value: unknown
  quote: string
  /**
   * found: the quote is in the contract; absent: nothing quoted for a term the contract does not state;
   * missing: the quote is not in the contract; off-topic: the quote is not about this term, so the value was dropped.
   */
  evidence: 'found' | 'absent' | 'missing' | 'off-topic'
}

export interface Review {
  fields: Record<FieldName, Extracted>
  values: Fields
  flags: Flag[]
  ms: number
}

export type Generate = (system: string, user: string, schema: unknown) => Promise<string>

export const SYSTEM = `You read Vietnamese business contracts for the buyer, Bên A, and fill in a JSON form.
For each field, first copy into "quote" the exact sentence or table row of the contract that states it, word for word. Then give "value".
If the contract does not state the term, use "" as the quote and the empty value the field allows (null, false, 0 or "none").
Never compute or guess a value that the quoted text does not support.

Fields:
${FIELD_NAMES.map((name) => `- ${name}: ${DESCRIPTIONS[name]}`).join('\n')}`

/** Lower case, one Unicode form, Markdown marks and runs of spaces removed: for comparing quotes with the contract. */
export function normalise(text: string): string {
  return text
    .normalize('NFC')
    .toLowerCase()
    .replace(/[*|_#`]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim()
    .replace(/[.;:,]+$/, '')
}

const EMPTY: Record<FieldName, unknown> = {
  supplier: null,
  contract_value: null,
  vat_included: null,
  payment_days: null,
  deposit_percent: 0,
  duration_months: null,
  auto_renewal: false,
  notice_days: null,
  penalty_percent: null,
  liability_cap_percent: null,
  dispute: 'none',
  confidentiality: false,
  warranty_months: null,
}

const fold = (text: string) =>
  text
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .replace(/[đĐ]/g, 'd')
    .toLowerCase()

export function checkEvidence(contract: string, value: unknown, quote: string, empty: unknown): Extracted['evidence'] {
  const q = normalise(quote)
  if (!q) return value === empty ? 'absent' : 'missing'
  return normalise(contract).includes(q) ? 'found' : 'missing'
}

export async function review(contract: string, generate: Generate): Promise<Review> {
  const start = performance.now()
  const raw = JSON.parse(await generate(SYSTEM, contract, SCHEMA)) as Record<string, { value?: unknown; quote?: unknown }>
  const fields = {} as Record<FieldName, Extracted>
  const values = {} as Record<FieldName, unknown>
  for (const name of FIELD_NAMES) {
    let value = raw[name]?.value ?? EMPTY[name]
    const quote = String(raw[name]?.quote ?? '')
    let evidence = checkEvidence(contract, value, quote, EMPTY[name])
    const topic = TOPICS[name]
    if (value !== EMPTY[name] && topic && !topic.test(fold(quote))) {
      value = EMPTY[name]
      evidence = 'off-topic'
    }
    fields[name] = { value, quote, evidence }
    values[name] = value
  }
  return { fields, values: values as unknown as Fields, flags: checklist(values as unknown as Fields), ms: performance.now() - start }
}
