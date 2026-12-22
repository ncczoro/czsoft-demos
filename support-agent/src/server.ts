/** A small local web server: the chat page, the staff page and their APIs. Binds to 127.0.0.1 only. */
import { randomUUID } from 'node:crypto'
import { createServer as createHttpServer, type Server } from 'node:http'
import { existsSync, readFileSync } from 'node:fs'
import { extname, join } from 'node:path'
import { type Conversation, newConversation, respond } from './agent.ts'
import { type Chat, MODELS, ollamaChat } from './ollama.ts'
import { ORDERS, SHOP } from './shop.ts'
import { Store } from './store.ts'

const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
}
export const MAX_MESSAGE = 500
const MAX_CONVERSATIONS = 200

export function createServer(chat: Chat, publicDir: string, makeStore: () => Store = () => new Store()): Server {
  let store = makeStore()
  const conversations = new Map<string, Conversation>()

  return createHttpServer(async (req, res) => {
    const send = (status: number, body: unknown, type = 'application/json; charset=utf-8') => {
      res.writeHead(status, { 'content-type': type, 'x-content-type-options': 'nosniff', 'cache-control': 'no-store' })
      res.end(typeof body === 'string' || Buffer.isBuffer(body) ? body : JSON.stringify(body))
    }
    const readJson = async (): Promise<Record<string, unknown>> => {
      let raw = ''
      for await (const part of req) {
        raw += part
        if (raw.length > 4096) throw new RangeError('too large')
      }
      return JSON.parse(raw || '{}')
    }
    try {
      const url = new URL(req.url ?? '/', 'http://localhost')
      const path = url.pathname

      if (req.method === 'POST' && path === '/api/chat') {
        const body = await readJson()
        const message = String(body.message ?? '').trim()
        if (!message || message.length > MAX_MESSAGE) return send(400, { error: `Write 1 to ${MAX_MESSAGE} characters` })
        let conversation = conversations.get(String(body.session ?? ''))
        if (!conversation) {
          conversation = newConversation(randomUUID())
          conversations.set(conversation.id, conversation)
          if (conversations.size > MAX_CONVERSATIONS) conversations.delete(conversations.keys().next().value!)
        }
        const turn = await respond(conversation, message, { chat, store })
        return send(200, { session: conversation.id, ...turn })
      }
      if (req.method === 'GET' && path === '/api/samples') {
        return send(200, {
          shop: SHOP,
          model: MODELS.chatModel,
          orders: ORDERS.map((o) => ({ code: o.code, phoneLast4: o.phone.slice(-4), status: store.order(o.code)?.status, items: o.items.map((i) => i.name) })),
        })
      }
      if (req.method === 'GET' && path === '/api/staff') {
        return send(200, { refunds: store.refunds(), tickets: store.tickets(), audit: store.audit() })
      }
      const decision = path.match(/^\/api\/refunds\/(\d+)\/(approve|reject)$/)
      if (req.method === 'POST' && decision) {
        const result = store.decideRefund(Number(decision[1]), decision[2] === 'approve')
        return result.ok ? send(200, result.value) : send(result.error === 'not_found' ? 404 : 409, { error: result.error })
      }
      if (req.method === 'POST' && path === '/api/reset') {
        store = makeStore()
        conversations.clear()
        return send(200, { ok: true })
      }
      if (req.method === 'GET') {
        const file = path === '/' ? '/index.html' : path === '/staff' ? '/staff.html' : path
        if (/^\/[\w-]+\.\w+$/.test(file) && TYPES[extname(file)] && existsSync(join(publicDir, file))) {
          return send(200, readFileSync(join(publicDir, file)), TYPES[extname(file)])
        }
      }
      send(404, { error: 'Not found' })
    } catch (error) {
      if (error instanceof RangeError) return send(413, { error: 'Request too large' })
      if (error instanceof SyntaxError) return send(400, { error: 'Invalid JSON' })
      send(500, { error: error instanceof Error ? error.message : String(error) })
    }
  })
}

if (import.meta.main) {
  const root = join(import.meta.dirname, '..')
  const port = Number(process.env.PORT ?? 4505)
  createServer(ollamaChat(), join(root, 'public')).listen(port, '127.0.0.1', () =>
    console.log(`Support agent on http://127.0.0.1:${port} (staff: /staff), model ${MODELS.chatModel}`),
  )
}
