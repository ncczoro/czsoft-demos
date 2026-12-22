/**
 * Reads one receipt photo: the model copies what is printed, code cleans it up and checks the arithmetic.
 * The model never decides whether a receipt is right. The checks below do, and they give the same answer for the
 * same numbers every time.
 */

export type Payment = 'cash' | 'card' | 'transfer' | 'ewallet' | 'unknown'
export interface Line {
  name: string
  qty: number
  unitPrice: number
  amount: number
}
export interface Receipt {
  merchant: string
  /** YYYY-MM-DD, or '' when the date is missing or not a real date. */
  date: string
  /** HH:MM, or ''. */
  time: string
  number: string
  payment: Payment
  items: Line[]
  subtotal: number
  discount: number
  vat: number
  vatAdded: boolean
  total: number
}

/** One arithmetic or sanity check. `expected` and `found` are in đồng (or a date for the date check). */
export interface Check {
  code: 'items' | 'line' | 'sum' | 'total' | 'vat' | 'date'
  ok: boolean
  /** The line number (from 1) for a 'line' check. */
  line?: number
  expected?: number | string
  found?: number | string
}

export interface ReadResult {
  receipt: Receipt
  checks: Check[]
  /** True when every check passes. Anything else goes to a person. */
  ok: boolean
  ms: number
}

/** Calls the vision model: a system prompt, a user prompt, one image as base64 and a JSON schema. Returns raw JSON text. */
export type Generate = (system: string, user: string, image: string, schema: object) => Promise<string>

export const SYSTEM = `You read photos of Vietnamese shop receipts and copy what is printed into JSON.

Copy, never calculate and never interpret. If a printed number looks wrong, copy it exactly as printed: code checks the arithmetic afterwards.

- merchant: the shop name at the top.
- number: the receipt or bill number, without its label.
- date: the date exactly as printed, without reformatting it, e.g. "05/11/2026", "05-11-2026", "Ngày 5 tháng 11 năm 2026" or "2026-11-05".
- time: HH:MM, when the receipt was printed or paid. If it shows "Giờ vào" and "Giờ ra", use "Giờ ra".

Amounts are whole numbers of đồng: "33.500", "33,500" and "33.500đ" all mean 33500.

- items: one entry per product line, in order: name, qty, unit_price and amount (the line total).
- subtotal: the amount printed next to "Tổng tiền hàng", "Cộng tiền hàng" or "Sub total".
- discount: the amount printed next to "Giảm giá", "Chiết khấu" or "Discount", as a positive number. 0 when there is none.
- vat: the VAT amount printed next to "VAT" or "Thuế GTGT". 0 when no VAT amount is printed. A percentage alone is not an amount.
- total: the amount printed next to "Thanh toán", "Tổng thanh toán", "Khách cần trả" or "TOTAL". Never the cash handed over, never the change.
- method: how the customer paid, word for word as printed, e.g. the words after "Hình thức thanh toán:" or "Hình thức:", or the label of the payment line under the total ("Tiền khách đưa", "Thẻ ****1234", "Ví điện tử", "Chuyển khoản", "Cash received", "Card", "E-wallet"). "" when nothing says how.
- paid: every line between the total and the thank-you message that says how the customer paid, even when it comes after a VAT line, each with its label word for word and its amount (0 when the line has no amount).`

export const USER = 'Read this receipt.'

export const SCHEMA = {
  type: 'object',
  properties: {
    merchant: { type: 'string' },
    number: { type: 'string' },
    date: { type: 'string' },
    time: { type: 'string' },
    items: {
      type: 'array',
      items: {
        type: 'object',
        properties: { name: { type: 'string' }, qty: { type: 'integer' }, unit_price: { type: 'integer' }, amount: { type: 'integer' } },
        required: ['name', 'qty', 'unit_price', 'amount'],
      },
    },
    subtotal: { type: 'integer' },
    discount: { type: 'integer' },
    vat: { type: 'integer' },
    total: { type: 'integer' },
    method: { type: 'string' },
    paid: {
      type: 'array',
      items: { type: 'object', properties: { label: { type: 'string' }, amount: { type: 'integer' } }, required: ['label', 'amount'] },
    },
  },
  required: ['merchant', 'number', 'date', 'time', 'items', 'subtotal', 'discount', 'vat', 'total', 'method', 'paid'],
} as const

/** Lower case, no accents, đ as d, punctuation as spaces. "THỬ" and "THỨ" both become "thu". */
export function fold(s: string): string {
  return s
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .replace(/đ/gi, 'd')
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .trim()
}

/** A whole number of đồng from whatever the model gave: 33500, "33.500", "33,500đ". Negative signs are dropped. */
export function toDong(value: unknown): number {
  if (typeof value === 'number' && Number.isFinite(value)) return Math.abs(Math.round(value))
  if (typeof value === 'string') {
    const digits = value.replace(/[^\d]/g, '')
    return digits ? Number(digits) : 0
  }
  return 0
}

const text = (value: unknown) => (typeof value === 'string' ? value.replace(/\s+/g, ' ').trim() : '')

/**
 * A real calendar date in YYYY-MM-DD, or ''. Reads the ways Vietnamese receipts print dates: 2026-11-05,
 * "Ngày 5 tháng 11 năm 2026", and day-first 05/11/2026, 05-11-2026 or 05.11.2026.
 */
export function toDate(value: unknown): string {
  const s = text(value).normalize('NFD').replace(/\p{M}/gu, '').replace(/đ/gi, 'd').toLowerCase()
  const patterns: [RegExp, [number, number, number]][] = [
    [/\b(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})\b/, [1, 2, 3]],
    [/\b(\d{1,2})\s*thang\s*(\d{1,2})\s*nam\s*(\d{4})\b/, [3, 2, 1]],
    [/\b(\d{1,2})[-/.](\d{1,2})[-/.](\d{4})\b/, [3, 2, 1]],
  ]
  for (const [pattern, [yi, mi, di]] of patterns) {
    const m = pattern.exec(s)
    if (!m) continue
    const iso = `${m[yi]}-${m[mi].padStart(2, '0')}-${m[di].padStart(2, '0')}`
    const date = new Date(`${iso}T00:00:00Z`)
    return !Number.isNaN(date.getTime()) && date.toISOString().slice(0, 10) === iso ? iso : ''
  }
  return ''
}

export function toTime(value: unknown): string {
  const m = /(\d{1,2})[:h](\d{2})/.exec(text(value))
  if (!m || Number(m[1]) > 23 || Number(m[2]) > 59) return ''
  return `${m[1].padStart(2, '0')}:${m[2]}`
}

/** The payment method from the words printed on the receipt. */
export function toPayment(value: unknown): Payment {
  const s = fold(text(value))
  if (/\b(vi dien tu|e ?wallet|ewallet|vi)\b/.test(s)) return 'ewallet'
  if (/chuyen khoan|transfer|\bqr\b|ngan hang|\bbank\b/.test(s)) return 'transfer'
  if (/tien mat|\bcash\b|khach dua|tien thua|\bchange\b/.test(s)) return 'cash'
  if (/\bthe\b|\bcard\b|visa|master/.test(s)) return 'card'
  return 'unknown'
}

/**
 * Turns the model's JSON into a Receipt with safe types. Missing or odd values become '' or 0, never a guess.
 * Whether VAT was added on top or included in the prices is worked out from the printed amounts, not asked of the model.
 */
export function normalise(raw: unknown): Receipt {
  const r = (raw && typeof raw === 'object' ? raw : {}) as Record<string, unknown>
  const items = (Array.isArray(r.items) ? r.items : [])
    .map((item): Line => {
      const i = (item && typeof item === 'object' ? item : {}) as Record<string, unknown>
      return { name: text(i.name), qty: toDong(i.qty), unitPrice: toDong(i.unit_price), amount: toDong(i.amount) }
    })
    .filter((l) => l.name || l.amount)
  const [subtotal, discount, vat, total] = [toDong(r.subtotal), toDong(r.discount), toDong(r.vat), toDong(r.total)]
  const base = (subtotal || items.reduce((sum, l) => sum + l.amount, 0)) - discount
  return {
    merchant: text(r.merchant),
    number: text(r.number).replace(/^(số|so|no\.?|bill|mã hđ|ma hd)\s*[:#.]?\s*/i, ''),
    date: toDate(r.date),
    time: toTime(r.time),
    payment: toPayment([r.method, ...(Array.isArray(r.paid) ? r.paid.map((p) => (p as { label?: unknown })?.label) : [])].map(text).join(' \n ')),
    items,
    subtotal,
    discount,
    vat,
    // Added when that explains the total better than included; the total check then says whether either does.
    vatAdded: vat > 0 && Math.abs(base + vat - total) < Math.abs(base - total),
    total,
  }
}

/** VAT rates in use in Vietnam for shops and restaurants: 5% (medicine, food staples), 8% (reduced) and 10%. */
export const VAT_RATES = [5, 8, 10]

/**
 * The checks a bookkeeper would do by hand. `today` is YYYY-MM-DD; a receipt dated after it is flagged.
 * A check that cannot apply (no subtotal printed, no VAT printed) is skipped rather than failed.
 */
export function check(r: Receipt, today: string): Check[] {
  const checks: Check[] = [{ code: 'items', ok: r.items.length > 0 }]
  r.items.forEach((l, i) => {
    const expected = l.qty * l.unitPrice
    if (expected !== l.amount) checks.push({ code: 'line', ok: false, line: i + 1, expected, found: l.amount })
  })
  if (r.items.length && r.items.every((l) => l.qty * l.unitPrice === l.amount)) checks.push({ code: 'line', ok: true })

  const sum = r.items.reduce((s, l) => s + l.amount, 0)
  if (r.subtotal) checks.push({ code: 'sum', ok: sum === r.subtotal, expected: sum, found: r.subtotal })
  const base = (r.subtotal || sum) - r.discount
  const expected = base + (r.vatAdded ? r.vat : 0)
  checks.push({ code: 'total', ok: expected === r.total, expected, found: r.total })

  if (r.vat) {
    // Added VAT is a share of the amount after discount; included VAT is the part of the total that is tax.
    const candidates = VAT_RATES.map((rate) => Math.round(r.vatAdded ? (base * rate) / 100 : (r.total * rate) / (100 + rate)))
    const nearest = candidates.reduce((a, b) => (Math.abs(b - r.vat) < Math.abs(a - r.vat) ? b : a))
    checks.push({ code: 'vat', ok: Math.abs(nearest - r.vat) <= 2, expected: nearest, found: r.vat })
  }
  checks.push({ code: 'date', ok: r.date !== '' && r.date <= today, expected: today, found: r.date })
  return checks
}

export async function read(image: string, generate: Generate, today = new Date().toISOString().slice(0, 10)): Promise<ReadResult> {
  const started = Date.now()
  const raw = await generate(SYSTEM, USER, image, SCHEMA)
  let parsed: unknown
  try {
    parsed = JSON.parse(raw)
  } catch {
    parsed = {}
  }
  const receipt = normalise(parsed)
  const checks = check(receipt, today)
  return { receipt, checks, ok: checks.every((c) => c.ok), ms: Date.now() - started }
}
