/** VietQR payment codes: make one for an order, and check one against the shop's own account. */
import { Banks, QRPay, type Bank } from 'vietnam-qr-pay'

/** Banks that can receive a VietQR transfer, by short name. */
export const BANKS: Bank[] = Banks.filter((bank) => bank.vietQRStatus >= 0 && !bank.deprecated).sort((a, b) =>
  a.shortName.localeCompare(b.shortName),
)

/** EMVCo additional-data fields, including the transfer note, hold at most 25 characters. */
export const NOTE_MAX = 25
/** EMVCo amounts hold at most 13 characters; VND has no decimals. */
export const AMOUNT_MAX = 9_999_999_999_999
const VIETQR_GUID = 'A000000727'

export interface Account {
  bankBin: string
  number: string
}

export type PaymentErrorCode = 'bank' | 'account' | 'amount' | 'note'

export class PaymentError extends Error {
  readonly code: PaymentErrorCode
  constructor(code: PaymentErrorCode) {
    super(code)
    this.code = code
  }
}

export function bankByBin(bin: string): Bank | undefined {
  return Banks.find((bank) => bank.bin === bin)
}

/**
 * Many banks drop accents and symbols from transfer notes, so the note is folded to plain letters first:
 * "Đơn hàng #123" → "Don hang 123". Cut to 25 characters.
 */
export function toTransferNote(text: string): string {
  return text
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .replace(/đ/g, 'd')
    .replace(/Đ/g, 'D')
    .replace(/[^A-Za-z0-9 ]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim()
    .slice(0, NOTE_MAX)
    .trim()
}

/** The VietQR text for a transfer of `amount` VND to `account`, with a note the shop can match to the order. */
export function makePayment(account: Account, amount: number, note: string): string {
  if (!bankByBin(account.bankBin)) throw new PaymentError('bank')
  if (!/^[A-Za-z0-9]{6,19}$/.test(account.number)) throw new PaymentError('account')
  if (!Number.isInteger(amount) || amount < 1 || amount > AMOUNT_MAX) throw new PaymentError('amount')
  const purpose = toTransferNote(note)
  if (!purpose) throw new PaymentError('note')
  return QRPay.initVietQR({ bankBin: account.bankBin, bankNumber: account.number, amount: String(amount), purpose }).build()
}

/** CRC-16/CCITT-FALSE, the checksum that ends every EMVCo code ("6304" + 4 hex digits). */
export function crc16(text: string): string {
  let crc = 0xffff
  for (const byte of new TextEncoder().encode(text)) {
    crc ^= byte << 8
    for (let bit = 0; bit < 8; bit++) crc = crc & 0x8000 ? ((crc << 1) ^ 0x1021) & 0xffff : (crc << 1) & 0xffff
  }
  return crc.toString(16).toUpperCase().padStart(4, '0')
}

export type FindingCode = 'unreadable' | 'checksum' | 'not-vietqr' | 'other-account' | 'no-amount' | 'amount' | 'note'

export interface Finding {
  code: FindingCode
  severity: 'error' | 'warning'
}

export interface Reading {
  bankBin?: string
  bank?: Bank
  account?: string
  amount?: number
  note?: string
  /** A dynamic code carries the amount; a static one leaves it to the customer. */
  dynamic: boolean
}

export interface Expected {
  account: Account
  amount?: number
  orderCode?: string
}

export interface CheckResult {
  reading?: Reading
  findings: Finding[]
}

function read(qr: QRPay): Reading {
  const bankBin = qr.consumer.bankBin
  return {
    bankBin,
    bank: bankBin ? bankByBin(bankBin) : undefined,
    account: qr.consumer.bankNumber,
    amount: qr.amount ? Number(qr.amount) : undefined,
    note: qr.additionalData.purpose,
    dynamic: qr.initMethod === '12',
  }
}

const squash = (text: string) => toTransferNote(text).replace(/ /g, '').toLowerCase()

/**
 * Checks a scanned code against what the shop expects. Catches a code pasted over the shop's own (another
 * account), a code edited by hand (checksum), and codes that cannot be matched to the order (amount, note).
 */
export function checkPayment(text: string, expected: Expected): CheckResult {
  const payload = text.trim()
  let qr = new QRPay(payload)
  const findings: Finding[] = []
  if (!qr.isValid) {
    // An edited code fails its checksum. Read it with the checksum recomputed, to show what it now claims.
    const body = payload.slice(0, -4)
    if (!/6304[0-9A-Fa-f]{4}$/.test(payload) || crc16(body) === payload.slice(-4).toUpperCase()) {
      return { findings: [{ code: 'unreadable', severity: 'error' }] }
    }
    qr = new QRPay(body + crc16(body))
    if (!qr.isValid) return { findings: [{ code: 'unreadable', severity: 'error' }] }
    findings.push({ code: 'checksum', severity: 'error' })
  }
  if (qr.provider.guid !== VIETQR_GUID) {
    return { findings: [...findings, { code: 'not-vietqr', severity: 'error' }] }
  }
  const reading = read(qr)
  if (reading.bankBin !== expected.account.bankBin || reading.account !== expected.account.number) {
    findings.push({ code: 'other-account', severity: 'error' })
  }
  if (expected.amount !== undefined) {
    if (reading.amount === undefined) findings.push({ code: 'no-amount', severity: 'warning' })
    else if (reading.amount !== expected.amount) findings.push({ code: 'amount', severity: 'error' })
  }
  if (expected.orderCode && !squash(reading.note ?? '').includes(squash(expected.orderCode))) {
    findings.push({ code: 'note', severity: 'warning' })
  }
  return { reading, findings }
}
