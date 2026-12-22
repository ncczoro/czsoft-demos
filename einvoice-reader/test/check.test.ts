import assert from 'node:assert/strict'
import { test } from 'node:test'
import { checkInvoice, findDuplicates, rateOf } from '../src/check.ts'
import { sample } from './helpers.ts'

const codes = (file: string) => checkInvoice(sample(file)).map((finding) => finding.code)

test('a correct, signed invoice has no findings', () => {
  assert.deepEqual(codes('01-phan-mem-0000101.xml'), [])
})

test('catches a line whose amount is not quantity × unit price', () => {
  const findings = checkInvoice(sample('02-van-phong-pham-0000102.xml'))
  assert.deepEqual(findings, [{ code: 'line-amount', severity: 'error', where: '2', expected: 225_000, actual: 252_000 }])
})

test('a trade-discount line reduces the taxable amount', () => {
  // Lines 1 360 000 + 252 000 − 50 000 discount = 1 562 000: no rate-amount finding.
  assert.ok(!codes('02-van-phong-pham-0000102.xml').includes('rate-amount'))
})

test('catches a wrong tax total, and notes a missing signature', () => {
  // The planted error is in the invoice's tax total only; the total payable was computed from it.
  assert.deepEqual(codes('04-van-chuyen-0000104.xml'), ['total-tax'])
  const findings = checkInvoice(sample('04-van-chuyen-0000104.xml'))
  assert.ok(findings.some((f) => f.code === 'total-tax' && f.expected === 1_008_000 && f.actual === 1_108_000))
  assert.deepEqual(codes('03-dao-tao-0000103.xml'), ['unsigned'])
})

test('lines not subject to VAT (KCT) carry no tax', () => {
  assert.equal(rateOf('KCT'), 0)
  assert.equal(rateOf('8%'), 0.08)
  assert.equal(rateOf('KHAC:5.26%'), 0.0526)
  assert.equal(rateOf('abc'), null)
})

test('finds the same invoice read twice', () => {
  const invoices = [
    '01-phan-mem-0000101.xml',
    '02-van-phong-pham-0000102.xml',
    '05-phan-mem-0000101-ban-sao.xml',
  ].map(sample)
  assert.deepEqual([...findDuplicates(invoices)], [[2, 0]])
})
