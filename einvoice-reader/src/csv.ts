/** One CSV row per invoice line, ready for a spreadsheet or an accounting import. UTF-8 with BOM for Excel. */
import type { Invoice } from './invoice.ts'

const COLUMNS = [
  'file',
  'date',
  'form',
  'symbol',
  'number',
  'seller_tax_code',
  'seller_name',
  'buyer_tax_code',
  'buyer_name',
  'line',
  'kind',
  'item',
  'unit',
  'quantity',
  'unit_price',
  'amount',
  'tax_rate',
  'status',
] as const

function cell(value: string | number): string {
  const s = String(value)
  return /[",\n\r]/.test(s) ? `"${s.replaceAll('"', '""')}"` : s
}

export function toCsv(rows: { invoice: Invoice; status: string }[]): string {
  const lines = [COLUMNS.join(',')]
  for (const { invoice, status } of rows) {
    for (const line of invoice.lines) {
      lines.push(
        [
          invoice.file,
          invoice.date,
          invoice.form,
          invoice.symbol,
          invoice.number,
          invoice.seller.taxCode,
          invoice.seller.name,
          invoice.buyer.taxCode,
          invoice.buyer.name,
          line.no,
          line.kind,
          line.name,
          line.unit,
          line.quantity,
          line.unitPrice,
          line.amount,
          line.taxRate,
          status,
        ]
          .map(cell)
          .join(','),
      )
    }
  }
  return '﻿' + lines.join('\r\n') + '\r\n'
}
