/** A small local web server: the page, the sample photos and POST /api/read. Binds to 127.0.0.1 only. */
import { createServer as createHttpServer, type Server } from 'node:http'
import { existsSync, readFileSync } from 'node:fs'
import { extname, join } from 'node:path'
import { MODELS, ollamaGenerate } from './ollama.ts'
import { type Generate, read } from './receipt.ts'

const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.jpg': 'image/jpeg',
}
/** Largest photo accepted, in bytes. The page scales photos down to 1600 pixels before sending, which is far below this. */
export const MAX_IMAGE = 6 * 1024 * 1024

/** JPEG or PNG, judged by the first bytes rather than by what the client claims. */
export function isImage(bytes: Buffer): boolean {
  const jpeg = bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff
  const png = bytes.subarray(0, 8).equals(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]))
  return jpeg || png
}

export function createServer(generate: Generate, root: string, today?: () => string): Server {
  const truths = JSON.parse(readFileSync(join(root, 'eval', 'receipts.json'), 'utf8')) as { id: string; file: string; layout: string; merchant: string }[]
  const samples = truths.map((t) => ({ id: t.id, image: `/${t.file}`, layout: t.layout, merchant: t.merchant }))

  return createHttpServer(async (req, res) => {
    const send = (status: number, body: unknown, type = 'application/json; charset=utf-8') => {
      res.writeHead(status, { 'content-type': type, 'x-content-type-options': 'nosniff', 'cache-control': 'no-store' })
      res.end(typeof body === 'string' || Buffer.isBuffer(body) ? body : JSON.stringify(body))
    }
    try {
      const path = new URL(req.url ?? '/', 'http://localhost').pathname
      if (req.method === 'POST' && path === '/api/read') {
        let raw = ''
        for await (const part of req) {
          raw += part
          if (raw.length > MAX_IMAGE * 1.4) {
            res.setHeader('connection', 'close')
            return send(413, { error: 'Photo too large' })
          }
        }
        let data = ''
        try {
          data = String((JSON.parse(raw || '{}') as { image?: unknown }).image ?? '')
        } catch {
          return send(400, { error: 'Invalid JSON' })
        }
        const base64 = data.replace(/^data:image\/(jpeg|png);base64,/, '')
        const bytes = Buffer.from(base64, 'base64')
        if (bytes.length > MAX_IMAGE) return send(413, { error: 'Photo too large' })
        if (bytes.length < 100 || !isImage(bytes)) return send(400, { error: 'Send a JPEG or PNG photo' })
        return send(200, await read(bytes.toString('base64'), generate, today?.()))
      }
      if (req.method === 'GET' && path === '/api/samples') return send(200, { model: MODELS.visionModel, samples })
      if (req.method === 'GET') {
        const file = path === '/' ? '/index.html' : path
        const allowed = /^\/[\w-]+\.(html|js|css)$/.test(file) || /^\/receipts\/(tuning|holdout)\/\d{2}\.jpg$/.test(file)
        const full = join(root, file.startsWith('/receipts/') ? '' : 'public', file)
        if (allowed && existsSync(full)) return send(200, readFileSync(full), TYPES[extname(file)])
      }
      send(404, { error: 'Not found' })
    } catch (error) {
      send(500, { error: error instanceof Error ? error.message : String(error) })
    }
  })
}

if (import.meta.main) {
  const port = Number(process.env.PORT ?? 4507)
  createServer(ollamaGenerate(), join(import.meta.dirname, '..')).listen(port, '127.0.0.1', () =>
    console.log(`Receipt reader on http://127.0.0.1:${port} (${MODELS.visionModel})`),
  )
}
