import assert from 'node:assert/strict'
import type { AddressInfo } from 'node:net'
import { join } from 'node:path'
import { after, before, test } from 'node:test'
import { PRODUCTS } from '../src/catalog.ts'
import { createSearch } from '../src/search.ts'
import { createServer } from '../src/server.ts'

const search = createSearch({ products: PRODUCTS, vectors: null, embed: async () => [] })
const server = createServer(search, join(import.meta.dirname, '..', 'public'))
let base = ''
before(async () => {
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve))
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}`
})
after(() => server.close())

test('GET /api/search returns the three result lists', async () => {
  const response = await fetch(`${base}/api/search?q=${encodeURIComponent('  quat tich dien ')}`)
  assert.equal(response.status, 200)
  const body = await response.json()
  assert.equal(body.query, 'quat tich dien')
  assert.equal(body.keyword.hits[0].id, 'quat-tich-dien')
  assert.equal(body.hybrid.semantic, false)
})

test('rejects empty and over-long queries, and other methods', async () => {
  assert.equal((await fetch(`${base}/api/search?q=%20`)).status, 400)
  assert.equal((await fetch(`${base}/api/search?q=${'x'.repeat(101)}`)).status, 400)
  assert.equal((await fetch(`${base}/api/search?q=x`, { method: 'POST' })).status, 405)
})

test('serves the page and its files, and nothing else', async () => {
  const page = await fetch(`${base}/`)
  assert.equal(page.status, 200)
  assert.match(await page.text(), /<div id="app"><\/div>/)
  assert.equal((await fetch(`${base}/app.js`)).headers.get('content-type'), 'text/javascript; charset=utf-8')
  assert.equal((await fetch(`${base}/../package.json`)).status, 404)
  assert.equal((await fetch(`${base}/%2e%2e/package.json`)).status, 404)
  const shop = await (await fetch(`${base}/api/shop`)).json()
  assert.equal(shop.products, PRODUCTS.length)
})
