import assert from 'node:assert/strict'
import type { AddressInfo } from 'node:net'
import { join } from 'node:path'
import { after, before, test } from 'node:test'
import type { Answer } from '../src/answer.ts'
import { createServer } from '../src/server.ts'

const fake = async (question: string): Promise<Answer> => ({
  question,
  answer: 'OK [1]',
  citations: [],
  retrieved: [],
  refused: false,
  ms: 1,
})
const server = createServer(fake, join(import.meta.dirname, '..', 'public'))
let base = ''
before(async () => {
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve))
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}`
})
after(() => server.close())

const askApi = (body: unknown) =>
  fetch(`${base}/api/ask`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) })

test('POST /api/ask answers a question', async () => {
  const response = await askApi({ question: '  Phép năm?  ' })
  assert.equal(response.status, 200)
  assert.equal(((await response.json()) as Answer).question, 'Phép năm?')
})

test('rejects empty and over-long questions', async () => {
  assert.equal((await askApi({ question: ' ' })).status, 400)
  assert.equal((await askApi({ question: 'x'.repeat(501) })).status, 400)
})

test('serves the page and its files, and nothing else', async () => {
  const page = await fetch(`${base}/`)
  assert.equal(page.status, 200)
  assert.match(page.headers.get('content-type') ?? '', /text\/html/)
  assert.equal((await fetch(`${base}/app.js`)).status, 200)
  assert.equal((await fetch(`${base}/../package.json`)).status, 404)
  assert.equal((await fetch(`${base}/%2e%2e%2fpackage.json`)).status, 404)
  assert.equal((await fetch(`${base}/missing.js`)).status, 404)
})
