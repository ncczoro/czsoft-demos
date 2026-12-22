/**
 * How long an order takes to reach the kitchen screen: 200 orders, each timed from sending it to the kitchen's
 * event stream receiving it. Runs on this machine, so it measures the software, not the restaurant's Wi-Fi.
 * Run: npm run bench
 */
import type { AddressInfo } from 'node:net'
import { join } from 'node:path'
import { tableKey } from '../src/menu.ts'
import { createServer } from '../src/server.ts'
import { Store } from '../src/store.ts'

const server = createServer(new Store(':memory:'), join(import.meta.dirname, '..', 'public'), 'bench')
await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve))
const base = `http://127.0.0.1:${(server.address() as AddressInfo).port}`

const arrived = new Map<number, number>()
const stream = await fetch(`${base}/api/events?kitchen=1`)
const reader = stream.body!.getReader()
void (async () => {
  let buffer = ''
  try {
    for (;;) {
      const { value, done } = await reader.read()
      if (done) break
      buffer += new TextDecoder().decode(value)
      for (const match of buffer.matchAll(/event: order\ndata: (.*)\n\n/g)) arrived.set(JSON.parse(match[1]).id, performance.now())
      buffer = buffer.slice(buffer.lastIndexOf('\n\n') + 2)
    }
  } catch {
    // The server closed the stream at the end of the run.
  }
})()

const times: number[] = []
for (let i = 0; i < 200; i++) {
  const table = 1 + (i % 12)
  const sent = performance.now()
  const response = await fetch(`${base}/api/orders`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ table, key: tableKey(table, 'bench'), items: [{ dishId: 'pho-bo', quantity: 1 }] }),
  })
  const { id } = await response.json()
  while (!arrived.has(id)) await new Promise((r) => setTimeout(r, 0))
  times.push(arrived.get(id)! - sent)
}
times.sort((a, b) => a - b)
const at = (q: number) => times[Math.floor(q * (times.length - 1))].toFixed(1)
console.log(`${times.length} orders reached the kitchen stream: median ${at(0.5)} ms, 95th percentile ${at(0.95)} ms, slowest ${at(1)} ms`)
server.closeAllConnections()
server.close()
