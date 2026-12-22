import assert from 'node:assert/strict'
import type { AddressInfo } from 'node:net'
import { join } from 'node:path'
import { after, before, test } from 'node:test'
import { canMove, isTableKey, tableKey } from '../src/menu.ts'
import { createServer } from '../src/server.ts'
import { Store } from '../src/store.ts'

const SECRET = 'test-secret'
const server = createServer(new Store(':memory:'), join(import.meta.dirname, '..', 'public'), SECRET)
let base = ''

before(async () => {
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve))
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}`
})
after(() => {
  server.closeAllConnections()
  server.close()
})

const post = (path: string, body: unknown) =>
  fetch(base + path, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) })
const order = (table: number, items: unknown[], key = tableKey(table, SECRET)) => post('/api/orders', { table, key, items })

/** Opens an event stream and collects what arrives, as a phone or the kitchen screen would. */
function listen(query: string) {
  const controller = new AbortController()
  let text = ''
  const ready = fetch(`${base}/api/events?${query}`, { signal: controller.signal }).then(async (response) => {
    const reader = response.body!.getReader()
    void (async () => {
      try {
        for (;;) {
          const { value, done } = await reader.read()
          if (done) break
          text += new TextDecoder().decode(value)
        }
      } catch {
        // aborted
      }
    })()
  })
  return {
    ready,
    text: () => text,
    async waitFor(fragment: string) {
      for (let i = 0; i < 100 && !text.includes(fragment); i++) await new Promise((r) => setTimeout(r, 10))
      return text.includes(fragment)
    },
    close: () => controller.abort(),
  }
}

test('each table has its own key; a key opens only its own table', () => {
  assert.equal(tableKey(5, SECRET), tableKey(5, SECRET))
  assert.notEqual(tableKey(5, SECRET), tableKey(6, SECRET))
  assert.notEqual(tableKey(5, SECRET), tableKey(5, 'another-secret'))
  assert.ok(isTableKey(5, tableKey(5, SECRET), SECRET))
  assert.ok(!isTableKey(6, tableKey(5, SECRET), SECRET))
  assert.ok(!isTableKey(13, tableKey(13, SECRET), SECRET), 'only 12 tables')
  assert.ok(!isTableKey(5, 'short', SECRET))
})

test('orders move forward one step at a time', () => {
  assert.ok(canMove('new', 'cooking') && canMove('cooking', 'ready') && canMove('ready', 'served'))
  assert.ok(!canMove('new', 'ready') && !canMove('ready', 'cooking') && !canMove('served', 'new'))
})

test('the total comes from the menu, whatever price the browser sends', async () => {
  const response = await order(2, [
    { dishId: 'pho-bo', quantity: 2, price: 1, note: 'ít hành' },
    { dishId: 'tra-da', quantity: 2 },
  ])
  assert.equal(response.status, 201)
  const placed = await response.json()
  assert.equal(placed.total, 2 * 65_000 + 2 * 5_000)
  assert.equal(placed.lines[0].note, 'ít hành')
  assert.equal(placed.status, 'new')
})

test('an order for another table, or without a key, is refused', async () => {
  assert.equal((await order(5, [{ dishId: 'pho-bo', quantity: 1 }], tableKey(4, SECRET))).status, 403)
  assert.equal((await order(5, [{ dishId: 'pho-bo', quantity: 1 }], '')).status, 403)
  assert.equal((await fetch(`${base}/api/table?table=5&key=${tableKey(4, SECRET)}`)).status, 403)
  assert.equal((await fetch(`${base}/api/events?table=5&key=nope`)).status, 403)
})

test('bad orders are refused with a reason', async () => {
  const reason = async (items: unknown[]) => (await (await order(1, items)).json()).error
  assert.equal(await reason([]), 'empty')
  assert.equal(await reason([{ dishId: 'lau-de', quantity: 1 }]), 'dish')
  assert.equal(await reason([{ dishId: 'pho-bo', quantity: 0 }]), 'quantity')
  assert.equal(await reason([{ dishId: 'pho-bo', quantity: 1.5 }]), 'quantity')
  assert.equal(await reason([{ dishId: 'pho-bo', quantity: 21 }]), 'quantity')
  assert.equal(await reason([{ dishId: 'pho-bo', quantity: 1, note: 'x'.repeat(61) }]), 'note')
})

test('a sold-out dish disappears from every open menu and cannot be ordered', async () => {
  const phone = listen(`table=3&key=${tableKey(3, SECRET)}`)
  await phone.ready
  assert.equal((await post('/api/menu/bun-cha', { soldOut: true })).status, 200)
  assert.ok(await phone.waitFor('"soldOut":["bun-cha"]'), 'the phone hears about it')
  assert.equal((await (await order(3, [{ dishId: 'bun-cha', quantity: 1 }])).json()).error, 'sold-out')
  assert.deepEqual((await (await fetch(base + '/api/menu')).json()).soldOut, ['bun-cha'])
  await post('/api/menu/bun-cha', { soldOut: false })
  assert.equal((await order(3, [{ dishId: 'bun-cha', quantity: 1 }])).status, 201)
  phone.close()
})

test('the kitchen sees every order live; a table sees only its own', async () => {
  const kitchen = listen('kitchen=1')
  const table7 = listen(`table=7&key=${tableKey(7, SECRET)}`)
  await Promise.all([kitchen.ready, table7.ready])
  const placed = await (await order(8, [{ dishId: 'com-tam', quantity: 1 }])).json()
  assert.ok(await kitchen.waitFor(`"id":${placed.id}`), 'the kitchen gets table 8’s order')
  assert.ok(!table7.text().includes(`"id":${placed.id}`), 'table 7 does not')

  const mine = await (await order(7, [{ dishId: 'ca-phe', quantity: 2, note: 'ít đá' }])).json()
  assert.ok(await table7.waitFor(`"id":${mine.id}`))
  assert.equal((await post(`/api/orders/${mine.id}/status`, { status: 'cooking' })).status, 200)
  assert.ok(await table7.waitFor('"status":"cooking"'), 'the guest sees the kitchen start')
  assert.equal((await post(`/api/orders/${mine.id}/status`, { status: 'new' })).status, 409)
  assert.equal((await post(`/api/orders/${mine.id}/status`, { status: 'served' })).status, 409)
  kitchen.close()
  table7.close()
})

test('the pages are served; table QR codes carry each table’s key', async () => {
  for (const page of ['/', '/kitchen.html', '/tables.html']) {
    const response = await fetch(base + page)
    assert.equal(response.status, 200, page)
    assert.match(await response.text(), /<div id="app"><\/div>/)
  }
  const { tables } = await (await fetch(base + '/api/tables')).json()
  assert.equal(tables.length, 12)
  assert.ok(tables[4].link.endsWith(`/?table=5&key=${tableKey(5, SECRET)}`))
  assert.match(tables[4].svg, /^<svg/)
  assert.equal((await fetch(base + '/../src/menu.ts')).status, 404)
})
