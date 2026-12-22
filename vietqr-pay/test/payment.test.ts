import assert from 'node:assert/strict'
import { test } from 'node:test'
import jsQR from 'jsqr'
import { QRPay } from 'vietnam-qr-pay'
import { BANKS, checkPayment, crc16, makePayment, PaymentError, toTransferNote } from '../src/payment.ts'
import { qrImage } from '../src/pixels.ts'
import { ORDER, SHOP, samplePayloads } from '../src/shop.ts'

const expected = { account: SHOP.account, amount: ORDER.amount, orderCode: ORDER.code }
const codes = (text: string) => checkPayment(text, expected).findings.map((finding) => finding.code)

test('transfer notes lose accents and symbols, and stop at 25 characters', () => {
  assert.equal(toTransferNote('Đơn hàng #123 – giao nhanh'), 'Don hang 123 giao nhanh')
  assert.equal(toTransferNote('DH000123 Thanh toán đơn hàng'), 'DH000123 Thanh toan don h')
  assert.equal(toTransferNote('DH000123 Thanh toán đơn hàng').length, 25)
  assert.equal(toTransferNote('  !!!  '), '')
})

test('a payment code matches the example published with the VietQR library', () => {
  // README of xuannghia/vietnam-qr-pay: ACB, account 257678859, 10,000 VND, note "Chuyen tien".
  assert.equal(
    makePayment({ bankBin: '970416', number: '257678859' }, 10000, 'Chuyển tiền'),
    '00020101021238530010A0000007270123000697041601092576788590208QRIBFTTA53037045405100005802VN62150811Chuyen tien630453E6',
  )
})

test('our checksum agrees with the library on every bank and many amounts', () => {
  let compared = 0
  for (const bank of BANKS) {
    for (const amount of [1, 999, 1_250_000, 9_999_999_999_999]) {
      const payload = makePayment({ bankBin: bank.bin, number: '0000000000' }, amount, 'DH1 test')
      assert.equal(crc16(payload.slice(0, -4)), payload.slice(-4))
      assert.equal(QRPay.genCRCCode(payload.slice(0, -4)), payload.slice(-4))
      compared++
    }
  }
  assert.ok(compared > 200)
})

test('bad input is refused before a code is made', () => {
  const account = SHOP.account
  const refused = (fn: () => unknown) => {
    try {
      fn()
      return 'made'
    } catch (error) {
      return error instanceof PaymentError ? error.code : 'other'
    }
  }
  assert.equal(refused(() => makePayment({ bankBin: '123456', number: '0000000000' }, 1000, 'x')), 'bank')
  assert.equal(refused(() => makePayment({ ...account, number: '0000 0000' }, 1000, 'x')), 'account')
  assert.equal(refused(() => makePayment(account, 0, 'x')), 'amount')
  assert.equal(refused(() => makePayment(account, 1500.5, 'x')), 'amount')
  assert.equal(refused(() => makePayment(account, 10_000_000_000_000, 'x')), 'amount')
  assert.equal(refused(() => makePayment(account, 1000, '###')), 'note')
})

test("the shop's own code passes every check", () => {
  const result = checkPayment(samplePayloads().shop, expected)
  assert.deepEqual(result.findings, [])
  assert.equal(result.reading?.bank?.shortName, 'Vietcombank')
  assert.equal(result.reading?.amount, 1_250_000)
  assert.equal(result.reading?.dynamic, true)
})

test('a code pasted over the shop code is caught: it pays another account', () => {
  assert.deepEqual(codes(samplePayloads().sticker), ['other-account'])
})

test('a code edited by hand fails its checksum, and still shows what it claims', () => {
  const result = checkPayment(samplePayloads().edited, expected)
  assert.deepEqual(
    result.findings.map((finding) => finding.code),
    ['checksum', 'amount'],
  )
  assert.equal(result.reading?.amount, 1_050_000)
})

test('a code without an amount or order number is a warning, not an error', () => {
  const result = checkPayment(samplePayloads().static, expected)
  assert.deepEqual(
    result.findings.map((finding) => [finding.code, finding.severity]),
    [
      ['no-amount', 'warning'],
      ['note', 'warning'],
    ],
  )
})

test('other codes are not mistaken for a payment', () => {
  assert.deepEqual(codes('https://example.com'), ['unreadable'])
  assert.deepEqual(codes(''), ['unreadable'])
  const vnpay = QRPay.initVNPayQR({ merchantId: '0000000001', merchantName: 'MAU', store: 'S', terminal: 'T' }).build()
  assert.deepEqual(codes(vnpay), ['not-vietqr'])
})

test('every sample code scans back to the same text from its image', () => {
  for (const [name, payload] of Object.entries(samplePayloads())) {
    const image = qrImage(payload)
    assert.equal(jsQR(image.data, image.width, image.height)?.data, payload, name)
  }
})
