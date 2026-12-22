import assert from 'node:assert/strict'
import type { AddressInfo } from 'node:net'
import { join } from 'node:path'
import { after, before, test } from 'node:test'
import { FIELD_NAMES } from '../src/fields.ts'
import { createServer } from '../src/server.ts'

const generate = async () => JSON.stringify(Object.fromEntries(FIELD_NAMES.map((n) => [n, { value: null, quote: '' }])))
const server = createServer(generate, join(import.meta.dirname, '..'))
let base = ''
before(async () => {
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve))
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}`
})
after(() => server.close())

const post = (body: unknown) =>
  fetch(`${base}/api/review`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: typeof body === 'string' ? body : JSON.stringify(body) })

test('lists the sample contracts and reviews one', async () => {
  const { samples } = await (await fetch(`${base}/api/samples`)).json()
  assert.equal(samples.length, 12)
  const response = await post({ text: samples[0].text })
  assert.equal(response.status, 200)
  const body = await response.json()
  assert.ok(body.flags.some((f: { id: string }) => f.id === 'liability'))
})

test('rejects text that is too short, too long or not JSON', async () => {
  assert.equal((await post({ text: 'ngắn' })).status, 400)
  assert.equal((await post({ text: 'x'.repeat(20_001) })).status, 400)
  assert.equal((await post('{')).status, 400)
})

test('serves the page and nothing outside public/', async () => {
  assert.match(await (await fetch(`${base}/`)).text(), /<div id="app"><\/div>/)
  assert.equal((await fetch(`${base}/../package.json`)).status, 404)
  assert.equal((await fetch(`${base}/contracts/tuning/01.md`)).status, 404)
})
