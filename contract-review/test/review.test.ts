import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { test } from 'node:test'
import { words } from '../scripts/make-contracts.ts'
import { checklist } from '../src/checklist.ts'
import { FIELD_NAMES, type Fields } from '../src/fields.ts'
import { checkEvidence, normalise, review } from '../src/review.ts'

const root = join(import.meta.dirname, '..')
const contract = readFileSync(join(root, 'contracts', 'tuning', '02.md'), 'utf8')
const truth = (JSON.parse(readFileSync(join(root, 'eval', 'contracts.json'), 'utf8')) as { truth: Fields }[])[1].truth

const CLEAN: Fields = {
  supplier: 'CÔNG TY MẪU',
  contract_value: 100_000_000,
  vat_included: true,
  payment_days: 30,
  deposit_percent: 10,
  duration_months: 12,
  auto_renewal: false,
  notice_days: 30,
  penalty_percent: 8,
  liability_cap_percent: 100,
  dispute: 'court_vn',
  confidentiality: true,
  warranty_months: 12,
}

/** A stand-in for the model that answers with the given values and quotes. */
const fake = (answers: Partial<Record<keyof Fields, { value: unknown; quote: string }>>) => async () =>
  JSON.stringify(Object.fromEntries(FIELD_NAMES.map((name) => [name, answers[name] ?? { value: truth[name], quote: '' }])))

test('quotes match the contract regardless of Markdown, spacing, case and a final full stop', () => {
  assert.equal(normalise('**Điều 2.**   Giá trị  hợp đồng.'), 'điều 2. giá trị hợp đồng')
  assert.equal(checkEvidence(contract, 120_000_000, 'Giá trị hợp đồng: 120.000.000 VNĐ, đã gồm VAT', null), 'found')
  assert.equal(checkEvidence(contract, 120_000_000, 'Giá trị hợp đồng là 999 đồng', null), 'missing')
  assert.equal(checkEvidence(contract, null, '', null), 'absent')
  assert.equal(checkEvidence(contract, 5, '', null), 'missing')
})

test('a value quoted from a sentence about something else is dropped', async () => {
  const r = await review(
    contract,
    fake({ payment_days: { value: 5, quote: 'Bên B xuất hoá đơn GTGT trong vòng 5 ngày làm việc sau khi nghiệm thu.' } }),
  )
  assert.equal(r.values.payment_days, null)
  assert.equal(r.fields.payment_days.evidence, 'off-topic')
  assert.ok(r.flags.some((f) => f.id === 'payment'))
})

test('the right values with real quotes give the expected flags', async () => {
  const quotes: Record<keyof Fields, string> = {
    supplier: '**BÊN B (Bên cung cấp):** CÔNG TY CỔ PHẦN MẪU L (DỮ LIỆU MẪU)',
    contract_value: 'Giá trị hợp đồng: 120.000.000 VNĐ, đã gồm VAT.',
    vat_included: 'Giá trị hợp đồng: 120.000.000 VNĐ, đã gồm VAT.',
    payment_days: 'Bên A thanh toán phần còn lại trong vòng sáu mươi (60) ngày kể từ ngày nghiệm thu.',
    deposit_percent: 'Bên A đặt cọc 50% giá trị hợp đồng, tương đương 60.000.000 đồng.',
    duration_months: 'Hợp đồng có thời hạn 12 tháng kể từ ngày ký.',
    auto_renewal: 'Hợp đồng được tự động gia hạn theo từng năm.',
    notice_days: 'Bên muốn chấm dứt phải báo cho bên kia trước ít nhất 30 ngày.',
    penalty_percent: 'Mức phạt vi phạm là mười hai phần trăm (12%) giá trị hợp đồng.',
    liability_cap_percent: 'Trách nhiệm bồi thường tối đa của mỗi bên bằng tổng giá trị hợp đồng.',
    dispute: 'Tranh chấp không tự thương lượng được sẽ đưa ra Toà án nhân dân có thẩm quyền tại Hà Nội giải quyết.',
    confidentiality: '',
    warranty_months: 'Thời gian bảo hành: sáu (6) tháng.',
  }
  const r = await review(contract, fake(Object.fromEntries(FIELD_NAMES.map((n) => [n, { value: truth[n], quote: quotes[n] }]))))
  for (const name of FIELD_NAMES) {
    assert.deepEqual(r.values[name], truth[name], name)
    assert.equal(r.fields[name].evidence, name === 'confidentiality' ? 'absent' : 'found', name)
  }
  assert.deepEqual(
    r.flags.map((f) => f.id).sort(),
    checklist(truth)
      .map((f) => f.id)
      .sort(),
  )
})

test('a value with no quote is not trusted', async () => {
  const r = await review(contract, fake({ penalty_percent: { value: 12, quote: '' } }))
  assert.equal(r.values.penalty_percent, null)
  assert.notEqual(r.fields.penalty_percent.evidence, 'found')
})

test('checklist: clean terms raise nothing; each rule fires at its threshold', () => {
  assert.deepEqual(checklist(CLEAN), [])
  const ids = (change: Partial<Fields>) => checklist({ ...CLEAN, ...change }).map((f) => f.id)
  assert.deepEqual(ids({ penalty_percent: 9 }), ['penalty'])
  assert.deepEqual(ids({ dispute: 'arbitration_abroad' }), ['dispute'])
  assert.deepEqual(ids({ payment_days: 29 }), ['payment'])
  assert.deepEqual(ids({ payment_days: null }), ['payment'])
  assert.deepEqual(ids({ deposit_percent: 31 }), ['deposit'])
  assert.deepEqual(ids({ auto_renewal: true, notice_days: 15 }), ['renewal'])
  assert.deepEqual(ids({ auto_renewal: true, notice_days: 30 }), [])
  assert.deepEqual(ids({ liability_cap_percent: null }), ['liability'])
  assert.deepEqual(ids({ warranty_months: 6 }), ['warranty'])
  assert.deepEqual(ids({ warranty_months: null }), [])
  assert.deepEqual(ids({ confidentiality: false }), ['confidentiality'])
  assert.deepEqual(ids({ contract_value: 500_000_000 }), ['approval'])
})

test('Vietnamese number words used in the contracts', () => {
  assert.equal(words(15), 'mười lăm')
  assert.equal(words(21), 'hai mươi mốt')
  assert.equal(words(24), 'hai mươi tư')
  assert.equal(words(40), 'bốn mươi')
  assert.equal(words(90), 'chín mươi')
})

test('every true value that is a number appears in its contract', () => {
  for (const set of ['contracts', 'holdout']) {
    for (const { file, truth: t } of JSON.parse(readFileSync(join(root, 'eval', `${set}.json`), 'utf8')) as { file: string; truth: Fields }[]) {
      const text = readFileSync(join(root, 'contracts', file), 'utf8')
      for (const n of [t.payment_days, t.penalty_percent, t.notice_days]) {
        if (n !== null) assert.ok(text.includes(String(n)) || text.includes(words(n)), `${file}: ${n}`)
      }
    }
  }
})
