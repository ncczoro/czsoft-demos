/** A small local web server: the chat page, and POST /api/ask. Binds to 127.0.0.1 only. */
import { createServer as createHttpServer, type Server } from 'node:http'
import { existsSync, readFileSync } from 'node:fs'
import { extname, join } from 'node:path'
import { ask, type Answer } from './answer.ts'
import { chat, embed, MODELS } from './ollama.ts'
import { loadIndex } from './store.ts'

const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
}
const MAX_QUESTION = 500

export function createServer(answer: (question: string) => Promise<Answer>, publicDir: string): Server {
  return createHttpServer(async (req, res) => {
    const send = (status: number, body: string, type = 'application/json; charset=utf-8') => {
      res.writeHead(status, { 'content-type': type, 'x-content-type-options': 'nosniff', 'cache-control': 'no-store' })
      res.end(body)
    }
    try {
      if (req.method === 'POST' && req.url === '/api/ask') {
        let raw = ''
        for await (const part of req) {
          raw += part
          if (raw.length > 4096) return send(413, JSON.stringify({ error: 'Request too large' }))
        }
        const question = String((JSON.parse(raw || '{}') as { question?: unknown }).question ?? '').trim()
        if (!question || question.length > MAX_QUESTION) {
          return send(400, JSON.stringify({ error: `Ask a question of 1 to ${MAX_QUESTION} characters` }))
        }
        return send(200, JSON.stringify(await answer(question)))
      }
      if (req.method === 'GET') {
        const path = req.url === '/' ? '/index.html' : (req.url ?? '').split('?')[0]
        const file = join(publicDir, path)
        if (/^\/[\w-]+\.\w+$/.test(path) && TYPES[extname(path)] && existsSync(file)) {
          return send(200, readFileSync(file, 'utf8'), TYPES[extname(path)])
        }
      }
      send(404, JSON.stringify({ error: 'Not found' }))
    } catch (error) {
      send(500, JSON.stringify({ error: error instanceof Error ? error.message : String(error) }))
    }
  })
}

if (import.meta.main) {
  const root = join(import.meta.dirname, '..')
  const index = loadIndex(join(root, 'data', 'index.json'), MODELS.embedModel)
  const port = Number(process.env.PORT ?? 4500)
  createServer((question) => ask(question, { index, embed: (t) => embed(t), chat: (m) => chat(m) }), join(root, 'public')).listen(
    port,
    '127.0.0.1',
    () => console.log(`Policy assistant on http://127.0.0.1:${port} (${MODELS.chatModel}, ${MODELS.embedModel}, ${index.chunks.length} sections)`),
  )
}
