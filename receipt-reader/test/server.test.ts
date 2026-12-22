import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import type { AddressInfo } from 'node:net'
import { join } from 'node:path'
import { after, before, test } from 'node:test'
import { createServer, isImage } from '../src/server.ts'

const root = join(import.meta.dirname, '..')
let seen = ''
const generate = async (_system: string, _user: string, image: string) => {
  seen = image
  return JSON.stringify({ merchant: 'TẠP HÓA MẪU', number: '1', date: '2026-12-01', time: '09:00', items: [{ name: 'Bánh', qty: 2, unit_price: 5000, amount: 10000 }], subtotal: 10000, discount: 0, vat: 0, total: 10000, method: 'Tiền mặt', paid: [] })
}
const server = createServer(generate, root, () => '2026-12-23')
let base = ''
before(async () => {
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve))
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}`
})
after(() => server.close())

const post = (body: unknown) =>
  fetch(`${base}/api/read`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: typeof body === 'string' ? body : JSON.stringify(body) })

test('lists the sample photos, serves one, and reads it', async () => {
  const { samples } = await (await fetch(`${base}/api/samples`)).json()
  assert.equal(samples.length, 16)
  const photo = await fetch(`${base}${samples[0].image}`)
  assert.equal(photo.headers.get('content-type'), 'image/jpeg')
  const bytes = Buffer.from(await photo.arrayBuffer())
  const response = await post({ image: `data:image/jpeg;base64,${bytes.toString('base64')}` })
  assert.equal(response.status, 200)
  const body = await response.json()
  assert.equal(body.ok, true)
  assert.equal(body.receipt.total, 10000)
  assert.equal(seen, bytes.toString('base64'))
})

test('rejects anything that is not a JPEG or PNG photo, and photos that are too large', async () => {
  assert.equal((await post({ image: Buffer.from('<svg>'.repeat(50)).toString('base64') })).status, 400)
  assert.equal((await post({})).status, 400)
  assert.equal((await post('{')).status, 400)
  assert.equal((await post({ image: 'A'.repeat(9_000_000) })).status, 413)
  assert.equal(isImage(readFileSync(join(root, 'receipts/tuning/01.jpg'))), true)
})

test('serves the page and nothing outside public/ and the photos', async () => {
  assert.match(await (await fetch(`${base}/`)).text(), /<div id="app"><\/div>/)
  assert.equal((await fetch(`${base}/../package.json`)).status, 404)
  assert.equal((await fetch(`${base}/receipts/tuning/01.html`)).status, 404)
  assert.equal((await fetch(`${base}/eval/receipts.json`)).status, 404)
})
