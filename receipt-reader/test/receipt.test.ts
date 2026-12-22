import assert from 'node:assert/strict'
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { test } from 'node:test'
import type { Truth } from '../scripts/make-receipts.ts'
import { inWords } from '../scripts/make-receipts.ts'
import { check, normalise, read, type Receipt, toDate, toDong, toPayment, toTime } from '../src/receipt.ts'
import { score } from '../src/score.ts'

const root = join(import.meta.dirname, '..')
const load = (file: string) => JSON.parse(readFileSync(join(root, 'eval', file), 'utf8')) as Truth[]
const tuning = load('receipts.json')
const holdout = load('holdout.json')
const TODAY = '2026-12-23'

/** A receipt as the model would return it, in the model's own key names. */
function modelJson(r: Receipt) {
  return {
    merchant: r.merchant,
    number: r.number,
    date: r.date,
    time: r.time,
    items: r.items.map((l) => ({ name: l.name, qty: l.qty, unit_price: l.unitPrice, amount: l.amount })),
    subtotal: r.subtotal.toLocaleString('de-DE'),
    discount: r.discount ? r.discount.toLocaleString('de-DE') : '',
    vat: r.vat ? `${r.vat.toLocaleString('de-DE')}đ` : '',
    total: String(r.total),
    method: { cash: 'Tiền mặt', card: 'Thẻ ****1234', transfer: 'Chuyển khoản', ewallet: 'Ví điện tử' }[r.payment as string],
    paid: [],
  }
}

test('reads amounts in the ways receipts print them', () => {
  assert.equal(toDong('33.500'), 33500)
  assert.equal(toDong('1,233,360đ'), 1233360)
  assert.equal(toDong(-7000), 7000)
  assert.equal(toDong(null), 0)
})

test('reads dates the ways receipts print them, day first, and accepts real dates only', () => {
  assert.equal(toDate('2026-11-05'), '2026-11-05')
  assert.equal(toDate('2026-11-20 16:36:01'), '2026-11-20')
  assert.equal(toDate('05/11/2026'), '2026-11-05')
  assert.equal(toDate('02-09-2026 - 08:12:30'), '2026-09-02')
  assert.equal(toDate('Ngày 11 tháng 12 năm 2026'), '2026-12-11')
  assert.equal(toDate('26 tháng 10 năm 2026'), '2026-10-26')
  assert.equal(toDate('2026-02-30'), '')
  assert.equal(toDate('hôm qua'), '')
  assert.equal(toTime('8:41'), '08:41')
  assert.equal(toTime('Giờ ra: 19:40:22'), '19:40')
  assert.equal(toTime('25:10'), '')
})

test('reads the payment method from the printed words', () => {
  assert.equal(toPayment('Tiền khách đưa'), 'cash')
  assert.equal(toPayment('Thẻ ****2346'), 'card')
  assert.equal(toPayment('Bank transfer (QR)'), 'transfer')
  assert.equal(toPayment('Chuyển khoản'), 'transfer')
  assert.equal(toPayment('Ví điện tử'), 'ewallet')
  assert.equal(toPayment('E-wallet'), 'ewallet')
  assert.equal(toPayment(''), 'unknown')
})

test('works out from the amounts whether VAT was added or included', () => {
  const added = normalise({ items: [{ name: 'A', qty: 1, unit_price: 100000, amount: 100000 }], subtotal: '100.000', vat: '8.000', total: '108.000' })
  assert.equal(added.vatAdded, true)
  const included = normalise({ items: [{ name: 'A', qty: 1, unit_price: 105000, amount: 105000 }], subtotal: '105.000', vat: '5.000', total: '105.000' })
  assert.equal(included.vatAdded, false)
})

test('normalise drops labels, empty lines and unknown payment words', () => {
  const r = normalise({ number: 'Số: HD004512', payment: 'crypto', discount: -7000, items: [{ name: '', amount: 0 }, { name: 'Bánh', qty: '2', unit_price: '5.000', amount: 10000 }] })
  assert.equal(r.number, 'HD004512')
  assert.equal(r.payment, 'unknown')
  assert.equal(r.discount, 7000)
  assert.deepEqual(r.items, [{ name: 'Bánh', qty: 2, unitPrice: 5000, amount: 10000 }])
  assert.equal(normalise('not an object').items.length, 0)
})

test('every correct receipt passes every check, and each printed mistake is flagged by the right check', () => {
  for (const truth of [...tuning, ...holdout]) {
    const failed = check(truth, TODAY).filter((c) => !c.ok).map((c) => c.code)
    if (truth.printedError) assert.ok(failed.includes(truth.printedError), truth.id)
    else assert.deepEqual(failed, [], truth.id)
  }
  assert.equal(tuning.filter((t) => t.printedError).length, 1)
  assert.equal(holdout.filter((t) => t.printedError).length, 1)
})

test('flags a wrong line, a wrong VAT amount and a date in the future', () => {
  const good = tuning.find((t) => t.vatAdded && !t.printedError)!
  const wrongLine = { ...good, items: good.items.map((l, i) => (i === 0 ? { ...l, amount: l.amount + 1000 } : l)) }
  assert.deepEqual(
    check(wrongLine, TODAY).filter((c) => !c.ok).map((c) => [c.code, c.line ?? 0]),
    [['line', 1], ['sum', 0]],
  )
  const wrongVat = { ...good, vat: good.vat + 5000, total: good.total + 5000 }
  assert.deepEqual(check(wrongVat, TODAY).filter((c) => !c.ok).map((c) => c.code), ['vat'])
  assert.deepEqual(check({ ...good, date: '2027-01-02' }, TODAY).filter((c) => !c.ok).map((c) => c.code), ['date'])
  assert.deepEqual(check({ ...good, date: '' }, TODAY).filter((c) => !c.ok).map((c) => c.code), ['date'])
})

test('read() turns the model answer into a checked receipt, and an empty answer is never accepted', async () => {
  const truth = holdout[1]
  const result = await read('aW1hZ2U=', async () => JSON.stringify(modelJson(truth)), TODAY)
  assert.equal(result.ok, true)
  assert.equal(score(truth, result.receipt).allRight, true)
  const broken = await read('aW1hZ2U=', async () => 'not json', TODAY)
  assert.equal(broken.ok, false)
  assert.ok(broken.checks.some((c) => c.code === 'items' && !c.ok))
})

test('scoring ignores accents in names but not a single wrong digit', () => {
  const truth = tuning[0]
  const accents = { ...truth, merchant: truth.merchant.normalize('NFD').replace(/\p{M}/gu, '') }
  assert.equal(score(truth, accents).allRight, true)
  const digit = { ...truth, total: truth.total + 1 }
  const s = score(truth, digit)
  assert.equal(s.numbersRight, false)
  assert.equal(s.fields.total, false)
  const shortRead = { ...truth, items: truth.items.slice(1) }
  assert.equal(score(truth, shortRead).numbersRight, false)
})

test('every receipt has its photo, and the two sets share no shop or item names', () => {
  for (const t of [...tuning, ...holdout]) {
    assert.ok(existsSync(join(root, t.file)), t.file)
    assert.ok(readFileSync(join(root, t.file.replace('.jpg', '.html')), 'utf8').includes('DỮ LIỆU MẪU'), t.id)
  }
  const names = (set: Truth[]) => new Set(set.flatMap((t) => [t.merchant, ...t.items.map((l) => l.name)]))
  const shared = [...names(tuning)].filter((n) => names(holdout).has(n))
  assert.deepEqual(shared, [])
})

test('writes amounts in Vietnamese words for restaurant bills', () => {
  assert.equal(inWords(1233360), 'Một triệu hai trăm ba mươi ba nghìn ba trăm sáu mươi đồng')
  assert.equal(inWords(105000), 'Một trăm linh năm nghìn đồng')
  assert.equal(inWords(2015000), 'Hai triệu không trăm mười lăm nghìn đồng')
})
