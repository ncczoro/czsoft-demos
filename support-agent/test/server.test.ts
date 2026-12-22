import assert from 'node:assert/strict'
import type { AddressInfo } from 'node:net'
import { join } from 'node:path'
import { after, before, test } from 'node:test'
import type { Chat } from '../src/ollama.ts'
import { createServer } from '../src/server.ts'
import { Store } from '../src/store.ts'

// A scripted model: asks for a refund of the frying pan on DH1002, then confirms.
const chat: Chat = async (messages) =>
  messages.at(-1)!.role === 'tool'
    ? { role: 'assistant', content: 'Đã gửi yêu cầu, nhân viên sẽ duyệt.' }
    : {
        role: 'assistant',
        content: '',
        tool_calls: [{ function: { name: 'request_refund', arguments: { order_code: 'DH1002', phone_last4: '5678', items: ['chảo'] } } }],
      }

const server = createServer(chat, join(import.meta.dirname, '..', 'public'), () => new Store(':memory:', '2026-12-23'))
let base = ''
before(async () => {
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve))
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}`
})
after(() => server.close())

const post = (path: string, body?: unknown) =>
  fetch(`${base}${path}`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: body === undefined ? undefined : JSON.stringify(body) })

test('a chat turn creates a request that staff can approve once', async () => {
  const response = await post('/api/chat', { message: 'Trả cái chảo đơn DH1002 đuôi 5678' })
  assert.equal(response.status, 200)
  const turn = await response.json()
  assert.ok(turn.session)
  assert.equal(turn.steps[0].amount, 350_000)
  const staff = await (await fetch(`${base}/api/staff`)).json()
  assert.equal(staff.refunds.find((r: { orderCode: string }) => r.orderCode === 'DH1002').status, 'pending')
  const id = staff.refunds.find((r: { orderCode: string }) => r.orderCode === 'DH1002').id
  assert.equal((await post(`/api/refunds/${id}/approve`)).status, 200)
  assert.equal((await post(`/api/refunds/${id}/reject`)).status, 409)
  assert.equal((await post('/api/refunds/999/approve')).status, 404)
  assert.ok(staff.audit.length >= 1)
})

test('rejects empty, over-long and malformed messages', async () => {
  assert.equal((await post('/api/chat', { message: ' ' })).status, 400)
  assert.equal((await post('/api/chat', { message: 'x'.repeat(501) })).status, 400)
  const bad = await fetch(`${base}/api/chat`, { method: 'POST', body: '{' })
  assert.equal(bad.status, 400)
})

test('reset restores the sample orders', async () => {
  await post('/api/reset')
  const staff = await (await fetch(`${base}/api/staff`)).json()
  assert.deepEqual(
    staff.refunds.map((r: { orderCode: string }) => r.orderCode),
    ['DH1005'],
  )
})

test('serves both pages and nothing outside public/', async () => {
  assert.match(await (await fetch(`${base}/`)).text(), /<div id="app"><\/div>/)
  assert.match(await (await fetch(`${base}/staff`)).text(), /<div id="app"><\/div>/)
  assert.equal((await fetch(`${base}/../package.json`)).status, 404)
  const samples = await (await fetch(`${base}/api/samples`)).json()
  assert.equal(samples.orders.length, 5)
})
