/**
 * Reads one Vietnamese e-invoice (hoá đơn điện tử) from its XML.
 * Tag names follow the tax authority's structure: Decision 1450/QĐ-TCT, amended by Decision 1510/QĐ-TCT.
 * Works on any W3C DOM: the browser's DOMParser, or @xmldom/xmldom in Node.
 */

export interface Party {
  name: string
  taxCode: string
  address: string
}

export interface Line {
  no: number
  /** TChat: 1 goods or service, 2 promotion, 3 trade discount, 4 note. */
  kind: string
  name: string
  unit: string
  quantity: number
  unitPrice: number
  amount: number
  /** TSuat: "10%", "8%", "5%", "0%", "KCT" (not subject to VAT), "KKKNT", or "KHAC:x%". */
  taxRate: string
}

export interface RateTotal {
  taxRate: string
  amount: number
  tax: number
}

export interface Invoice {
  file: string
  version: string
  title: string
  /** KHMSHDon: invoice type, 1 = VAT invoice. */
  form: string
  /** KHHDon: symbol, e.g. K26TAA. */
  symbol: string
  /** SHDon: invoice number. */
  number: string
  /** NLap: date issued, YYYY-MM-DD. */
  date: string
  currency: string
  paymentMethod: string
  seller: Party
  buyer: Party
  lines: Line[]
  byRate: RateTotal[]
  totals: {
    beforeTax: number
    tax: number
    /** TTCKTMai: trade discount on the whole invoice. */
    discount: number
    total: number
    inWords: string
  }
  /** A seller signature element is present. It is not verified cryptographically. */
  signed: boolean
}

export class InvoiceError extends Error {}

function children(el: Element | undefined, name: string): Element[] {
  const out: Element[] = []
  if (!el) return out
  const nodes = el.childNodes
  for (let i = 0; i < nodes.length; i++) {
    const node = nodes.item(i)
    if (node && node.nodeType === 1 && (node as Element).localName === name) out.push(node as Element)
  }
  return out
}

function at(el: Element | undefined, ...path: string[]): Element | undefined {
  let current = el
  for (const name of path) {
    current = children(current, name)[0]
    if (!current) return undefined
  }
  return current
}

function text(el: Element | undefined, ...path: string[]): string {
  return at(el, ...path)?.textContent?.trim() ?? ''
}

function amount(el: Element | undefined, ...path: string[]): number {
  const raw = text(el, ...path)
  if (raw === '') return 0
  const value = Number(raw)
  if (!Number.isFinite(value)) throw new InvoiceError(`${path.join('/')} is not a number: "${raw}"`)
  return value
}

function party(el: Element | undefined): Party {
  return { name: text(el, 'Ten'), taxCode: text(el, 'MST'), address: text(el, 'DChi') }
}

/** Reads an invoice from a parsed XML document. Accepts a bare HDon or one wrapped in a TDiep message. */
export function readInvoice(doc: Document, file: string): Invoice {
  const root = doc.getElementsByTagName('HDon').item(0) ?? undefined
  if (!root) throw new InvoiceError('No HDon element: this is not a Vietnamese e-invoice')
  const data = at(root, 'DLHDon')
  const general = at(data, 'TTChung')
  const content = at(data, 'NDHDon')
  if (!general || !content) throw new InvoiceError('Missing TTChung or NDHDon')

  const lines = children(at(content, 'DSHHDVu'), 'HHDVu').map((item, index) => ({
    no: amount(item, 'STT') || index + 1,
    kind: text(item, 'TChat') || '1',
    name: text(item, 'THHDVu'),
    unit: text(item, 'DVTinh'),
    quantity: amount(item, 'SLuong'),
    unitPrice: amount(item, 'DGia'),
    amount: amount(item, 'ThTien'),
    taxRate: text(item, 'TSuat'),
  }))

  const payment = at(content, 'TToan')
  const byRate = children(at(payment, 'THTTLTSuat'), 'LTSuat').map((rate) => ({
    taxRate: text(rate, 'TSuat'),
    amount: amount(rate, 'ThTien'),
    tax: amount(rate, 'TThue'),
  }))

  const sellerSignature = at(root, 'DSCKS', 'NBan')
  return {
    file,
    version: text(general, 'PBan'),
    title: text(general, 'THDon'),
    form: text(general, 'KHMSHDon'),
    symbol: text(general, 'KHHDon'),
    number: text(general, 'SHDon'),
    date: text(general, 'NLap'),
    currency: text(general, 'DVTTe') || 'VND',
    paymentMethod: text(general, 'HTTToan'),
    seller: party(at(content, 'NBan')),
    buyer: party(at(content, 'NMua')),
    lines,
    byRate,
    totals: {
      beforeTax: amount(payment, 'TgTCThue'),
      tax: amount(payment, 'TgTThue'),
      discount: amount(payment, 'TTCKTMai'),
      total: amount(payment, 'TgTTTBSo'),
      inWords: text(payment, 'TgTTTBChu'),
    },
    signed: children(sellerSignature, 'Signature').length > 0,
  }
}
