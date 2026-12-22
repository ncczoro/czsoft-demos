/** Arithmetic and bookkeeping checks on a parsed invoice. Amounts are VND; 1 VND of rounding is allowed. */
import type { Invoice } from './invoice.ts'

export type Severity = 'error' | 'warning'

export type FindingCode =
  | 'missing-field'
  | 'line-amount'
  | 'rate-amount'
  | 'rate-tax'
  | 'total-before-tax'
  | 'total-tax'
  | 'total'
  | 'discount-not-checked'
  | 'unknown-rate'
  | 'unsigned'
  | 'duplicate'

export interface Finding {
  code: FindingCode
  severity: Severity
  /** Line number (STT) or tax rate the finding is about. */
  where?: string
  expected?: number
  actual?: number
}

const TOLERANCE = 1

/** Tax rate as a fraction: "10%" → 0.1. "KCT" and "KKKNT" carry no VAT → 0. Unknown → null. */
export function rateOf(taxRate: string): number | null {
  const value = taxRate.trim().toUpperCase()
  if (value === 'KCT' || value === 'KKKNT') return 0
  const match = /^(?:KHAC:)?(\d+(?:\.\d+)?)%$/.exec(value)
  return match ? Number(match[1]) / 100 : null
}

function off(expected: number, actual: number): boolean {
  return Math.abs(expected - actual) > TOLERANCE
}

/** Signed contribution of a line to the taxable amount: discounts subtract, promotions and notes add nothing. */
function lineValue(kind: string, amount: number): number {
  if (kind === '3') return -amount
  if (kind === '2' || kind === '4') return 0
  return amount
}

export function checkInvoice(invoice: Invoice): Finding[] {
  const findings: Finding[] = []
  const required: [string, string][] = [
    ['KHHDon', invoice.symbol],
    ['SHDon', invoice.number],
    ['NLap', invoice.date],
    ['NBan/MST', invoice.seller.taxCode],
    ['NBan/Ten', invoice.seller.name],
  ]
  for (const [where, value] of required) {
    if (!value) findings.push({ code: 'missing-field', severity: 'error', where })
  }

  const sums = new Map<string, number>()
  for (const line of invoice.lines) {
    if (line.kind === '1' && line.quantity && line.unitPrice) {
      const expected = Math.round(line.quantity * line.unitPrice)
      if (off(expected, line.amount)) {
        findings.push({ code: 'line-amount', severity: 'error', where: String(line.no), expected, actual: line.amount })
      }
    }
    if (line.kind !== '4') {
      sums.set(line.taxRate, (sums.get(line.taxRate) ?? 0) + lineValue(line.kind, line.amount))
    }
  }

  let taxSum = 0
  let amountSum = 0
  const rates = invoice.byRate.length > 0 ? invoice.byRate : [...sums].map(([taxRate, amount]) => ({ taxRate, amount, tax: NaN }))
  for (const rate of rates) {
    amountSum += rate.amount
    const fromLines = sums.get(rate.taxRate)
    if (invoice.byRate.length > 0 && fromLines !== undefined && off(fromLines, rate.amount)) {
      findings.push({ code: 'rate-amount', severity: 'error', where: rate.taxRate, expected: fromLines, actual: rate.amount })
    }
    const fraction = rateOf(rate.taxRate)
    if (fraction === null) {
      findings.push({ code: 'unknown-rate', severity: 'warning', where: rate.taxRate })
      continue
    }
    const expectedTax = Math.round(rate.amount * fraction)
    taxSum += Number.isNaN(rate.tax) ? expectedTax : rate.tax
    if (!Number.isNaN(rate.tax) && off(expectedTax, rate.tax)) {
      findings.push({ code: 'rate-tax', severity: 'error', where: rate.taxRate, expected: expectedTax, actual: rate.tax })
    }
  }

  const { beforeTax, tax, discount, total } = invoice.totals
  if (off(amountSum, beforeTax)) {
    findings.push({ code: 'total-before-tax', severity: 'error', expected: amountSum, actual: beforeTax })
  }
  if (off(taxSum, tax)) {
    findings.push({ code: 'total-tax', severity: 'error', expected: taxSum, actual: tax })
  }
  if (discount > 0) {
    findings.push({ code: 'discount-not-checked', severity: 'warning', actual: discount })
  } else if (off(beforeTax + tax, total)) {
    findings.push({ code: 'total', severity: 'error', expected: beforeTax + tax, actual: total })
  }
  if (!invoice.signed) findings.push({ code: 'unsigned', severity: 'warning' })
  return findings
}

/** The same seller, form, symbol and number identify one invoice. */
export function invoiceKey(invoice: Invoice): string {
  return [invoice.seller.taxCode, invoice.form, invoice.symbol, Number(invoice.number)].join('|')
}

/** For each invoice that repeats an earlier one, the index of the first. */
export function findDuplicates(invoices: Invoice[]): Map<number, number> {
  const first = new Map<string, number>()
  const duplicates = new Map<number, number>()
  invoices.forEach((invoice, index) => {
    const key = invoiceKey(invoice)
    const seen = first.get(key)
    if (seen === undefined) first.set(key, index)
    else duplicates.set(index, seen)
  })
  return duplicates
}
