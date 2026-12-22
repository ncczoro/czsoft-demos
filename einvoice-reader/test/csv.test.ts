import assert from 'node:assert/strict'
import { test } from 'node:test'
import { toCsv } from '../src/csv.ts'
import { inWords } from '../scripts/words.ts'
import { sample } from './helpers.ts'

test('one row per line, with a BOM for Excel and quoting where needed', () => {
  const csv = toCsv([{ invoice: sample('02-van-phong-pham-0000102.xml'), status: '1 error, "line 2"' }])
  assert.ok(csv.startsWith('\uFEFFfile,date,form,symbol,number,'))
  const rows = csv.trim().split('\r\n')
  assert.equal(rows.length, 1 + 3)
  assert.match(rows[1], /Giấy in A4 \(ram\)/)
  assert.ok(rows[1].endsWith(',"1 error, ""line 2"""'))
})

test('amounts in Vietnamese words, as on invoices', () => {
  assert.equal(inWords(1_080_000), 'Một triệu không trăm tám mươi nghìn đồng')
  assert.equal(inWords(21_000), 'Hai mươi mốt nghìn đồng')
  assert.equal(inWords(15_000), 'Mười lăm nghìn đồng')
  assert.equal(inWords(1_500_005), 'Một triệu năm trăm nghìn không trăm linh năm đồng')
  assert.equal(inWords(0), 'Không đồng')
})
