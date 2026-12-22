import assert from 'node:assert/strict'
import { test } from 'node:test'
import { InvoiceError } from '../src/invoice.ts'
import { parseXml, sample } from './helpers.ts'

test('reads the general fields, parties and lines', () => {
  const invoice = sample('01-phan-mem-0000101.xml')
  assert.equal(invoice.form, '1')
  assert.equal(invoice.symbol, 'K26TAA')
  assert.equal(invoice.number, '0000101')
  assert.equal(invoice.date, '2026-12-01')
  assert.equal(invoice.currency, 'VND')
  assert.equal(invoice.seller.taxCode, '0000000001')
  assert.match(invoice.seller.name, /DỮ LIỆU MẪU/)
  assert.equal(invoice.buyer.taxCode, '0000000002')
  assert.equal(invoice.lines.length, 2)
  assert.deepEqual(invoice.lines[1], {
    no: 2,
    kind: '1',
    name: 'Thiết bị mạng mẫu',
    unit: 'Cái',
    quantity: 2,
    unitPrice: 1_500_000,
    amount: 3_000_000,
    taxRate: '10%',
  })
})

test('reads totals by tax rate and for the invoice', () => {
  const invoice = sample('01-phan-mem-0000101.xml')
  assert.deepEqual(invoice.byRate, [
    { taxRate: '8%', amount: 12_000_000, tax: 960_000 },
    { taxRate: '10%', amount: 3_000_000, tax: 300_000 },
  ])
  assert.deepEqual(invoice.totals, {
    beforeTax: 15_000_000,
    tax: 1_260_000,
    discount: 0,
    total: 16_260_000,
    inWords: 'Mười sáu triệu hai trăm sáu mươi nghìn đồng',
  })
})

test('sees whether a seller signature is present', () => {
  assert.equal(sample('01-phan-mem-0000101.xml').signed, true)
  assert.equal(sample('03-dao-tao-0000103.xml').signed, false)
})

test('accepts an invoice wrapped in a TDiep message', () => {
  const invoice = parseXml(
    '<TDiep><TTChung><PBan>2.0.0</PBan></TTChung><DLieu><HDon><DLHDon><TTChung><KHHDon>K26TAA</KHHDon><SHDon>7</SHDon></TTChung><NDHDon><NBan><MST>0000000009</MST></NBan></NDHDon></DLHDon></HDon></DLieu></TDiep>',
  )
  assert.equal(invoice.number, '7')
  assert.equal(invoice.seller.taxCode, '0000000009')
})

test('rejects XML that is not an e-invoice', () => {
  assert.throws(() => parseXml('<Order><Id>1</Id></Order>'), InvoiceError)
})

test('rejects a field that should be a number', () => {
  assert.throws(
    () => parseXml('<HDon><DLHDon><TTChung/><NDHDon><TToan><TgTTTBSo>abc</TgTTTBSo></TToan></NDHDon></DLHDon></HDon>'),
    /TgTTTBSo is not a number/,
  )
})
