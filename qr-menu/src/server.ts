/** Menu, orders and live updates (server-sent events) on node:http. Run: npm start */
import { randomBytes } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createServer as createHttpServer, type IncomingMessage, type ServerResponse } from 'node:http'
import { dirname, extname, join } from 'node:path'
import { renderSVG } from 'uqr'
import { canMove, isTableKey, MENU, RESTAURANT, STATUSES, tableKey, type Status } from './menu.ts'
import { Store, type Order } from './store.ts'

const TYPES: Record<string, string> = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.css': 'text/css; charset=utf-8' }
const HEADERS = { 'cache-control': 'no-store', 'x-content-type-options': 'nosniff' }

function send(res: ServerResponse, status: number, body: unknown, type = 'application/json; charset=utf-8') {
  res.writeHead(status, { 'content-type': type, ...HEADERS })
  res.end(typeof body === 'string' || Buffer.isBuffer(body) ? body : JSON.stringify(body))
}

async function readJson(req: IncomingMessage): Promise<Record<string, unknown> | null> {
  let body = ''
  for await (const chunk of req) {
    body += chunk
    if (body.length > 8192) return null
  }
  try {
    const value = JSON.parse(body)
    return value && typeof value === 'object' ? value : null
  } catch {
    return null
  }
}

/** Open event streams: the kitchen sees every order, a table sees only its own. */
class Hub {
  private clients = new Set<{ res: ServerResponse; table?: number }>()

  add(req: IncomingMessage, res: ServerResponse, table?: number) {
    res.writeHead(200, { 'content-type': 'text/event-stream; charset=utf-8', connection: 'keep-alive', ...HEADERS })
    res.write('retry: 2000\n\n')
    const client = { res, table }
    this.clients.add(client)
    const ping = setInterval(() => res.write(': ping\n\n'), 25_000)
    ping.unref()
    req.on('close', () => {
      clearInterval(ping)
      this.clients.delete(client)
    })
  }

  send(event: string, data: unknown, table?: number) {
    const message = `event: ${event}\ndata: ${JSON.stringify(data)}\n\n`
    for (const client of this.clients) {
      if (client.table === undefined || table === undefined || client.table === table) client.res.write(message)
    }
  }

  close() {
    for (const client of this.clients) client.res.end()
  }
}

/** Midnight today in Vietnam (UTC+7), so a table sees today's orders only. */
const startOfDay = (now: number) => Date.parse(`${new Date(now + 7 * 3_600_000).toISOString().slice(0, 10)}T00:00:00+07:00`)

export function createServer(store: Store, publicDir: string, secret: string, clock: () => number = Date.now) {
  const hub = new Hub()
  const server = createHttpServer(async (req, res) => {
    const url = new URL(req.url ?? '/', 'http://localhost')
    const now = clock()
    const table = Number(url.searchParams.get('table'))
    const key = url.searchParams.get('key') ?? ''
    try {
      if (req.method === 'GET' && url.pathname === '/api/menu') {
        return send(res, 200, { restaurant: RESTAURANT.name, menu: MENU, soldOut: store.soldOut() })
      }
      if (req.method === 'GET' && url.pathname === '/api/table') {
        if (!isTableKey(table, key, secret)) return send(res, 403, { error: 'table' })
        return send(res, 200, { table, orders: store.forTable(table, startOfDay(now)) })
      }
      if (req.method === 'GET' && url.pathname === '/api/events') {
        if (url.searchParams.has('kitchen')) return hub.add(req, res)
        if (!isTableKey(table, key, secret)) return send(res, 403, { error: 'table' })
        return hub.add(req, res, table)
      }
      if (req.method === 'POST' && url.pathname === '/api/orders') {
        const body = await readJson(req)
        if (!body) return send(res, 400, { error: 'body' })
        if (!isTableKey(Number(body.table), String(body.key ?? ''), secret)) return send(res, 403, { error: 'table' })
        const order = store.place(Number(body.table), body.items as never, now)
        if (typeof order === 'string') return send(res, 400, { error: order })
        hub.send('order', order, order.table)
        return send(res, 201, order)
      }
      if (req.method === 'GET' && url.pathname === '/api/kitchen') {
        return send(res, 200, { orders: store.open(), soldOut: store.soldOut(), now })
      }
      const status = url.pathname.match(/^\/api\/orders\/(\d+)\/status$/)
      if (req.method === 'POST' && status) {
        const body = await readJson(req)
        const order = store.get(Number(status[1]))
        const next = String(body?.status) as Status
        if (!order) return send(res, 404, { error: 'not-found' })
        if (!STATUSES.includes(next) || !canMove(order.status, next)) return send(res, 409, { error: 'status' })
        const updated = store.setStatus(order.id, next, now)!
        hub.send('status', updated, updated.table)
        return send(res, 200, updated)
      }
      const dish = url.pathname.match(/^\/api\/menu\/([a-z-]+)$/)
      if (req.method === 'POST' && dish) {
        const body = await readJson(req)
        if (!store.setSoldOut(dish[1], body?.soldOut === true)) return send(res, 404, { error: 'not-found' })
        hub.send('menu', { soldOut: store.soldOut() })
        return send(res, 200, { soldOut: store.soldOut() })
      }
      if (req.method === 'GET' && url.pathname === '/api/tables') {
        const origin = `http://${req.headers.host ?? 'localhost'}`
        return send(res, 200, {
          restaurant: RESTAURANT.name,
          tables: Array.from({ length: RESTAURANT.tables }, (_, i) => {
            const link = `${origin}/?table=${i + 1}&key=${tableKey(i + 1, secret)}`
            return { table: i + 1, link, svg: renderSVG(link, { ecc: 'M', border: 2, pixelSize: 6 }) }
          }),
        })
      }
      if (req.method === 'GET' && /^\/([\w-]+\.\w+)?$/.test(url.pathname)) {
        const file = join(publicDir, url.pathname === '/' ? 'index.html' : url.pathname.slice(1))
        if (existsSync(file) && TYPES[extname(file)]) return send(res, 200, readFileSync(file), TYPES[extname(file)])
      }
      return send(res, 404, { error: 'not-found' })
    } catch (error) {
      console.error(error)
      return send(res, 500, { error: 'server' })
    }
  })
  server.on('close', () => hub.close())
  return Object.assign(server, { hub })
}

/** The table-key secret, kept on disk so printed QR codes keep working after a restart. */
function loadSecret(path: string): string {
  if (process.env.TABLE_SECRET) return process.env.TABLE_SECRET
  if (existsSync(path)) return readFileSync(path, 'utf8').trim()
  mkdirSync(dirname(path), { recursive: true })
  const secret = randomBytes(32).toString('base64url')
  writeFileSync(path, secret, { mode: 0o600 })
  return secret
}

export type { Order }

if (import.meta.main) {
  const root = join(import.meta.dirname, '..')
  const store = new Store(process.env.DB ?? join(root, 'data', 'orders.db'))
  const secret = loadSecret(join(root, 'data', 'secret.txt'))
  const port = Number(process.env.PORT ?? 4503)
  createServer(store, join(root, 'public'), secret).listen(port, '127.0.0.1', () => {
    console.log(`QR menu demo on http://127.0.0.1:${port}`)
    console.log(`  Table QR codes: http://127.0.0.1:${port}/tables.html`)
    console.log(`  Kitchen screen: http://127.0.0.1:${port}/kitchen.html`)
    console.log(`  Table 5:        http://127.0.0.1:${port}/?table=5&key=${tableKey(5, secret)}`)
  })
}
