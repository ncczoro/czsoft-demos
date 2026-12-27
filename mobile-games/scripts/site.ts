/** Serves the built folder and shares the games out over a few browsers, so the scripts finish in about a minute. */
import { createServer } from 'node:http'
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
import { dirname, extname, join, normalize } from 'node:path'
import { fileURLToPath } from 'node:url'
import { launch, type Browser } from './chrome.ts'

export const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const DIST = join(ROOT, 'dist')
const TYPES: Record<string, string> = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css' }

/** Every game's id, from its folder. */
export const IDS = readdirSync(join(ROOT, 'src/games'), { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => d.name)

export async function serve(): Promise<{ url: string; close(): void }> {
  if (!existsSync(join(DIST, 'play.html'))) throw new Error('Run `npm run build` first.')
  const server = createServer((request, response) => {
    const path = normalize(new URL(request.url!, 'http://x').pathname)
    const file = join(DIST, path === '/' ? 'index.html' : path)
    if (!file.startsWith(DIST) || !existsSync(file) || !statSync(file).isFile()) {
      // Browsers ask for an icon by themselves; that is not an error of the page.
      response.writeHead(path === '/favicon.ico' ? 204 : 404).end()
      return
    }
    response.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream' }).end(readFileSync(file))
  })
  await new Promise<void>((ok) => server.listen(0, '127.0.0.1', ok))
  const { port } = server.address() as { port: number }
  return { url: `http://127.0.0.1:${port}/`, close: () => (server.closeAllConnections(), server.close()) }
}

/** Runs `work` for every item, on `many` browsers at once. A page in a hidden tab would not draw, so each gets its own. */
export async function share<T, R>(items: readonly T[], many: number, work: (item: T, browser: Browser) => Promise<R>): Promise<R[]> {
  const out = new Array<R>(items.length)
  let next = 0
  await Promise.all(
    Array.from({ length: Math.min(many, items.length) }, async () => {
      const browser = await launch()
      try {
        while (next < items.length) {
          const i = next++
          out[i] = await work(items[i]!, browser)
        }
      } finally {
        await browser.close()
      }
    }),
  )
  return out
}
