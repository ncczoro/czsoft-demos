/** A small local web server: the review page, sample contracts and POST /api/review. Binds to 127.0.0.1 only. */
import { createServer as createHttpServer, type Server } from 'node:http'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { extname, join } from 'node:path'
import { POLICY } from './checklist.ts'
import { MODELS, ollamaGenerate } from './ollama.ts'
import { type Generate, review } from './review.ts'

const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
}
export const MAX_CONTRACT = 20_000

export function createServer(generate: Generate, root: string): Server {
  const samplesDir = join(root, 'contracts', 'tuning')
  const samples = readdirSync(samplesDir)
    .filter((f) => f.endsWith('.md'))
    .sort()
    .map((file) => {
      const text = readFileSync(join(samplesDir, file), 'utf8')
      return { id: file.replace('.md', ''), title: text.split('\n')[0].replace(/^#\s*/, ''), text }
    })

  return createHttpServer(async (req, res) => {
    const send = (status: number, body: unknown, type = 'application/json; charset=utf-8') => {
      res.writeHead(status, { 'content-type': type, 'x-content-type-options': 'nosniff', 'cache-control': 'no-store' })
      res.end(typeof body === 'string' || Buffer.isBuffer(body) ? body : JSON.stringify(body))
    }
    try {
      const path = new URL(req.url ?? '/', 'http://localhost').pathname
      if (req.method === 'POST' && path === '/api/review') {
        let raw = ''
        for await (const part of req) {
          raw += part
          if (raw.length > MAX_CONTRACT * 4) return send(413, { error: 'Request too large' })
        }
        let text = ''
        try {
          text = String((JSON.parse(raw || '{}') as { text?: unknown }).text ?? '').trim()
        } catch {
          return send(400, { error: 'Invalid JSON' })
        }
        if (text.length < 50 || text.length > MAX_CONTRACT) return send(400, { error: `Paste a contract of 50 to ${MAX_CONTRACT} characters` })
        return send(200, await review(text, generate))
      }
      if (req.method === 'GET' && path === '/api/samples') {
        return send(200, { model: MODELS.chatModel, policy: POLICY, samples })
      }
      if (req.method === 'GET') {
        const file = path === '/' ? '/index.html' : path
        const full = join(root, 'public', file)
        if (/^\/[\w-]+\.\w+$/.test(file) && TYPES[extname(file)] && existsSync(full)) return send(200, readFileSync(full), TYPES[extname(file)])
      }
      send(404, { error: 'Not found' })
    } catch (error) {
      send(500, { error: error instanceof Error ? error.message : String(error) })
    }
  })
}

if (import.meta.main) {
  const port = Number(process.env.PORT ?? 4506)
  createServer(ollamaGenerate(), join(import.meta.dirname, '..')).listen(port, '127.0.0.1', () =>
    console.log(`Contract review on http://127.0.0.1:${port} (${MODELS.chatModel})`),
  )
}
