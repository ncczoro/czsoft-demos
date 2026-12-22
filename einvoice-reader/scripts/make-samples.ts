/**
 * Writes the synthetic sample invoices in public/samples/. Every company, tax code and signature is invented:
 * names say "DỮ LIỆU MẪU" (sample data) and tax codes are 000000000x.
 * Run: npm run samples
 */
import { mkdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { inWords } from './words.ts'

interface SampleLine {
  name: string
  unit: string
  quantity: number
  unitPrice: number
  taxRate: string
  kind?: string
  /** Override the computed amount, to plant an error. */
  amount?: number
}

interface Sample {
  file: string
  number: number
  date: string
  payment: string
  seller: [name: string, taxCode: string, address: string]
  buyer: [name: string, taxCode: string, address: string]
  lines: SampleLine[]
  signed: boolean
  /** Add this to the tax total, to plant an error. */
  taxError?: number
}

const SELLER_A: Sample['seller'] = ['CÔNG TY TNHH PHẦN MỀM MẪU A (DỮ LIỆU MẪU)', '0000000001', 'Địa chỉ mẫu, TP. Hồ Chí Minh']
const SELLER_C: Sample['seller'] = ['CÔNG TY CP VĂN PHÒNG PHẨM MẪU C (DỮ LIỆU MẪU)', '0000000003', 'Địa chỉ mẫu, Hà Nội']
const SELLER_D: Sample['seller'] = ['TRUNG TÂM ĐÀO TẠO MẪU D (DỮ LIỆU MẪU)', '0000000004', 'Địa chỉ mẫu, Đà Nẵng']
const SELLER_E: Sample['seller'] = ['CÔNG TY TNHH VẬN TẢI MẪU E (DỮ LIỆU MẪU)', '0000000005', 'Địa chỉ mẫu, Cần Thơ']
const BUYER: Sample['buyer'] = ['CÔNG TY CP THƯƠNG MẠI MẪU B (DỮ LIỆU MẪU)', '0000000002', 'Địa chỉ mẫu, TP. Hồ Chí Minh']

const softwareInvoice: Omit<Sample, 'file'> = {
  number: 101,
  date: '2026-12-01',
  payment: 'Chuyển khoản',
  seller: SELLER_A,
  buyer: BUYER,
  lines: [
    { name: 'Bảo trì hệ thống tháng 12/2026', unit: 'Tháng', quantity: 1, unitPrice: 12_000_000, taxRate: '8%' },
    { name: 'Thiết bị mạng mẫu', unit: 'Cái', quantity: 2, unitPrice: 1_500_000, taxRate: '10%' },
  ],
  signed: true,
}

export const SAMPLES: Sample[] = [
  { file: '01-phan-mem-0000101.xml', ...softwareInvoice },
  {
    file: '02-van-phong-pham-0000102.xml',
    number: 102,
    date: '2026-12-03',
    payment: 'Tiền mặt',
    seller: SELLER_C,
    buyer: BUYER,
    lines: [
      { name: 'Giấy in A4 (ram)', unit: 'Ram', quantity: 20, unitPrice: 68_000, taxRate: '8%' },
      // Planted error: 5 × 45,000 is 225,000, typed as 252,000.
      { name: 'Bút bi (hộp 20 cây)', unit: 'Hộp', quantity: 5, unitPrice: 45_000, taxRate: '8%', amount: 252_000 },
      { name: 'Chiết khấu thương mại', unit: '', quantity: 0, unitPrice: 0, taxRate: '8%', kind: '3', amount: 50_000 },
    ],
    signed: true,
  },
  {
    file: '03-dao-tao-0000103.xml',
    number: 103,
    date: '2026-12-08',
    payment: 'Chuyển khoản',
    seller: SELLER_D,
    buyer: BUYER,
    lines: [
      { name: 'Khoá đào tạo kế toán nội bộ', unit: 'Khoá', quantity: 1, unitPrice: 8_000_000, taxRate: 'KCT' },
      { name: 'Tài liệu in kèm khoá học', unit: 'Bộ', quantity: 10, unitPrice: 150_000, taxRate: '8%' },
    ],
    signed: false,
  },
  {
    file: '04-van-chuyen-0000104.xml',
    number: 104,
    date: '2026-12-15',
    payment: 'Chuyển khoản',
    seller: SELLER_E,
    buyer: BUYER,
    lines: [{ name: 'Cước vận chuyển TP. Hồ Chí Minh – Hà Nội', unit: 'Chuyến', quantity: 3, unitPrice: 4_200_000, taxRate: '8%' }],
    signed: true,
    // Planted error: tax total 100,000 higher than 8% of the amount.
    taxError: 100_000,
  },
  // The first invoice again, as when a supplier emails it twice.
  { file: '05-phan-mem-0000101-ban-sao.xml', ...softwareInvoice },
]

function escape(value: string | number): string {
  return String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;')
}

function tag(name: string, value: string | number): string {
  return `<${name}>${escape(value)}</${name}>`
}

function rateFraction(taxRate: string): number {
  return taxRate.endsWith('%') ? Number(taxRate.slice(0, -1)) / 100 : 0
}

export function toXml(sample: Sample): string {
  const lines = sample.lines.map((line, index) => {
    const kind = line.kind ?? '1'
    const amount = line.amount ?? Math.round(line.quantity * line.unitPrice)
    return { ...line, kind, amount, no: index + 1 }
  })
  const rates = new Map<string, number>()
  for (const line of lines) {
    const signed = line.kind === '3' ? -line.amount : line.amount
    rates.set(line.taxRate, (rates.get(line.taxRate) ?? 0) + signed)
  }
  const byRate = [...rates].map(([taxRate, amount]) => ({ taxRate, amount, tax: Math.round(amount * rateFraction(taxRate)) }))
  const beforeTax = byRate.reduce((sum, rate) => sum + rate.amount, 0)
  const tax = byRate.reduce((sum, rate) => sum + rate.tax, 0) + (sample.taxError ?? 0)
  const total = beforeTax + tax
  const [sellerName, sellerTax, sellerAddress] = sample.seller
  const [buyerName, buyerTax, buyerAddress] = sample.buyer

  const signature = sample.signed
    ? '<DSCKS><NBan><Signature xmlns="http://www.w3.org/2000/09/xmldsig#" Id="seller">' +
      '<SignedInfo><Reference URI="#data"><DigestValue>DU-LIEU-MAU</DigestValue></Reference></SignedInfo>' +
      '<SignatureValue>CHU-KY-MAU-KHONG-PHAI-CHU-KY-THAT</SignatureValue>' +
      `<KeyInfo><X509Data><X509SubjectName>CN=${escape(sellerName)}</X509SubjectName></X509Data></KeyInfo>` +
      '</Signature></NBan></DSCKS>'
    : '<DSCKS></DSCKS>'

  return [
    '<?xml version="1.0" encoding="UTF-8"?>',
    '<!-- Synthetic sample made by CZsoft for a demo. Not a real invoice. -->',
    '<HDon>',
    '  <DLHDon Id="data">',
    '    <TTChung>',
    `      ${tag('PBan', '2.0.0')}${tag('THDon', 'Hóa đơn giá trị gia tăng')}${tag('KHMSHDon', '1')}${tag('KHHDon', 'K26TAA')}`,
    `      ${tag('SHDon', String(sample.number).padStart(7, '0'))}${tag('NLap', sample.date)}${tag('DVTTe', 'VND')}${tag('HTTToan', sample.payment)}`,
    '    </TTChung>',
    '    <NDHDon>',
    `      <NBan>${tag('Ten', sellerName)}${tag('MST', sellerTax)}${tag('DChi', sellerAddress)}</NBan>`,
    `      <NMua>${tag('Ten', buyerName)}${tag('MST', buyerTax)}${tag('DChi', buyerAddress)}</NMua>`,
    '      <DSHHDVu>',
    ...lines.map(
      (line) =>
        `        <HHDVu>${tag('TChat', line.kind)}${tag('STT', line.no)}${tag('THHDVu', line.name)}` +
        (line.unit ? tag('DVTinh', line.unit) : '') +
        (line.quantity ? tag('SLuong', line.quantity) + tag('DGia', line.unitPrice) : '') +
        `${tag('ThTien', line.amount)}${tag('TSuat', line.taxRate)}</HHDVu>`,
    ),
    '      </DSHHDVu>',
    '      <TToan>',
    '        <THTTLTSuat>',
    ...byRate.map((rate) => `          <LTSuat>${tag('TSuat', rate.taxRate)}${tag('ThTien', rate.amount)}${tag('TThue', rate.tax)}</LTSuat>`),
    '        </THTTLTSuat>',
    `        ${tag('TgTCThue', beforeTax)}${tag('TgTThue', tax)}${tag('TgTTTBSo', total)}`,
    `        ${tag('TgTTTBChu', inWords(total))}`,
    '      </TToan>',
    '    </NDHDon>',
    '  </DLHDon>',
    `  ${signature}`,
    '</HDon>',
    '',
  ].join('\n')
}

if (import.meta.main) {
  const dir = join(import.meta.dirname, '..', 'public', 'samples')
  mkdirSync(dir, { recursive: true })
  for (const sample of SAMPLES) writeFileSync(join(dir, sample.file), toXml(sample))
  writeFileSync(join(dir, 'index.json'), JSON.stringify(SAMPLES.map((sample) => sample.file), null, 2) + '\n')
  console.log(`Wrote ${SAMPLES.length} samples to ${dir}`)
}
