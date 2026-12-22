/** A small local web server: the search page and GET /api/search. Binds to 127.0.0.1 only. */
import { createServer as createHttpServer, type Server } from 'node:http'
import { existsSync, readFileSync } from 'node:fs'
import { extname, join } from 'node:path'
import { CATEGORIES, PRODUCTS, SHOP } from './catalog.ts'
import { embed, MODELS } from './ollama.ts'
import { createSearch, type Results } from './search.ts'
import { loadVectors } from './semantic.ts'

const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
}
export const MAX_QUERY = 100

export function createServer(search: (query: string) => Promise<Results>, publicDir: string): Server {
  return createHttpServer(async (req, res) => {
    const send = (status: number, body: string | Buffer, type = 'application/json; charset=utf-8') => {
      res.writeHead(status, { 'content-type': type, 'x-content-type-options': 'nosniff', 'cache-control': 'no-store' })
      res.end(body)
    }
    try {
      const url = new URL(req.url ?? '/', 'http://localhost')
      if (req.method !== 'GET') return send(405, JSON.stringify({ error: 'Method not allowed' }))
      if (url.pathname === '/api/search') {
        const query = (url.searchParams.get('q') ?? '').trim()
        if (!query || query.length > MAX_QUERY) {
          return send(400, JSON.stringify({ error: `Search for 1 to ${MAX_QUERY} characters` }))
        }
        return send(200, JSON.stringify(await search(query)))
      }
      if (url.pathname === '/api/shop') {
        return send(200, JSON.stringify({ shop: SHOP, products: PRODUCTS.length, categories: CATEGORIES }))
      }
      const path = url.pathname === '/' ? '/index.html' : url.pathname
      const file = join(publicDir, path)
      if (/^\/[\w-]+\.\w+$/.test(path) && TYPES[extname(path)] && existsSync(file)) {
        return send(200, readFileSync(file), TYPES[extname(path)])
      }
      send(404, JSON.stringify({ error: 'Not found' }))
    } catch (error) {
      send(500, JSON.stringify({ error: error instanceof Error ? error.message : String(error) }))
    }
  })
}

if (import.meta.main) {
  const root = join(import.meta.dirname, '..')
  const vectors = loadVectors(join(root, 'data', 'vectors.json'), MODELS.embedModel)
  if (!vectors) console.warn('No meaning index yet: searching by keyword only. Run "npm run index" with Ollama running.')
  const search = createSearch({ products: PRODUCTS, vectors, embed: (t) => embed(t) })
  const port = Number(process.env.PORT ?? 4504)
  createServer(search, join(root, 'public')).listen(port, '127.0.0.1', () =>
    console.log(`Product search on http://127.0.0.1:${port} (${PRODUCTS.length} products, ${vectors ? MODELS.embedModel : 'keyword only'})`),
  )
}
