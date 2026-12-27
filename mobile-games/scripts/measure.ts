/**
 * Measures every game and writes measurements.json:
 *   kb      what a phone downloads to play it (engine, game and styles, gzip)
 *   frame   main-thread time to update and draw one frame, 95th percentile, with the CPU slowed four times
 *   facts   the numbers its own tests found
 *   npm run build && npm run measure            all games
 *   npm run measure -- sudoku klondike          only these, printed but not saved
 */
import { execFile } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { cpus, platform, release } from 'node:os'
import { join } from 'node:path'
import { gzipSync } from 'node:zlib'
import { Rng } from '../src/engine/rng.ts'
import { PHONE, sleep } from './chrome.ts'
import { IDS, ROOT, serve, share } from './site.ts'

interface Chunk {
  file: string
  imports?: string[]
  css?: string[]
}
export interface Measured {
  kb: number
  frame: number
  facts: string[]
}
const SLOWER = 4
const SECONDS = 2.4
/** What every game must stay under: a fast start on a slow connection, and half a frame at 60 frames a second. */
const LIMIT = { kb: 20, frame: 8 }

const only = process.argv.slice(2)
const ids = only.length ? only : IDS

/* ---------- Size ---------- */

const chunks = JSON.parse(readFileSync(join(ROOT, 'dist/.vite/manifest.json'), 'utf8')) as Record<string, Chunk>
const zipped = new Map<string, number>()
const weigh = (file: string): number => {
  if (!zipped.has(file)) zipped.set(file, gzipSync(readFileSync(join(ROOT, 'dist', file)), { level: 9 }).length)
  return zipped.get(file)!
}
/** Every file a chunk needs, but not the gallery page that imports them all. */
function needs(key: string, seen = new Set<string>()): Set<string> {
  const chunk = chunks[key]!
  seen.add(chunk.file)
  for (const next of chunk.imports ?? []) if (!seen.has(chunks[next]!.file) && !next.endsWith('.html')) needs(next, seen)
  return seen
}
const styles = Object.values(chunks).flatMap((c) => c.css ?? []).find((f) => f.includes('play'))!
const kb = (id: string): number => {
  const total = [...needs(`src/games/${id}/game.ts`), styles].reduce((sum, file) => sum + weigh(file), 0)
  return Math.round(total / 102.4) / 10
}

/* ---------- Facts ---------- */

const facts = (id: string): Promise<string[]> =>
  new Promise((resolve, reject) => {
    execFile(process.execPath, [join(ROOT, 'src/games', id, 'rules.test.ts')], { maxBuffer: 1e8 }, (error, out) => {
      if (error) return reject(new Error(`the tests of ${id} fail`))
      resolve([...out.matchAll(/^(?:# )?fact: (.*)$/gm)].map((m) => m[1]!))
    })
  })

/* ---------- Frame time ---------- */

// Times every frame in which something was drawn. The stage saves the canvas state once a frame, which marks those.
const WATCH = `(() => {
  const raw = requestAnimationFrame.bind(window)
  const save = CanvasRenderingContext2D.prototype.save
  let drawn = false
  window.times = []
  CanvasRenderingContext2D.prototype.save = function () { drawn = true; return save.call(this) }
  window.requestAnimationFrame = (then) => raw((now) => {
    drawn = false
    const from = performance.now()
    then(now)
    if (drawn) times.push(performance.now() - from)
  })
})()`

const server = await serve()
const from = performance.now()
const [speed, found] = await Promise.all([
  share(ids, Number(process.env.BROWSERS ?? 3), async (id, browser) => {
    const page = await browser.page(PHONE)
    const rng = new Rng(3)
    await page.send('Page.addScriptToEvaluateOnNewDocument', { source: WATCH })
    await page.goto(`${server.url}play.html?g=${id}&lang=en&seed=3&start`)
    await page.until('window.mounted && document.querySelector(".czg canvas").width > 10')
    await page.send('Emulation.setCPUThrottlingRate', { rate: SLOWER })
    // The first frames also build the backgrounds; the game is measured once it runs.
    await sleep(300)
    await page.eval('times.length = 0')
    const end = performance.now() + SECONDS * 1000
    while (performance.now() < end) {
      if (rng.chance(0.75)) await page.tap(rng.range(20, 370), rng.range(80, 700))
      else await page.key(rng.pick(['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Enter']))
      await page.eval('document.querySelector(".czg-panel") && mounted.start()')
      await sleep(60)
    }
    const times = (await page.eval<number[]>('times')).sort((a, b) => a - b)
    await page.close()
    if (times.length < 10) throw new Error(`${id}: only ${times.length} frames`)
    return Math.round(times[Math.floor(times.length * 0.95)]! * 10) / 10
  }),
  // The tests need no browser, so they run beside it.
  (async () => {
    const out: string[][] = []
    const list = [...ids.entries()]
    await Promise.all(Array.from({ length: 2 }, async () => {
      for (let job = list.shift(); job; job = list.shift()) out[job[0]] = await facts(job[1])
    }))
    return out
  })(),
])
server.close()

const games: Record<string, Measured> = Object.fromEntries(ids.map((id, i) => [id, { kb: kb(id), frame: speed[i]!, facts: found[i]! }]))
for (const [id, m] of Object.entries(games)) console.log(`${id.padEnd(20)} ${m.kb.toFixed(1).padStart(5)} KB  ${m.frame.toFixed(1).padStart(5)} ms  ${m.facts.join(' | ')}`)
const all = Object.values(games)
const missing = ids.filter((id) => !games[id]!.facts.length)
if (missing.length) throw new Error(`no fact from the tests of ${missing.join(', ')}`)
const heavy = ids.filter((id) => games[id]!.kb > LIMIT.kb || games[id]!.frame > LIMIT.frame)
if (heavy.length) throw new Error(`over ${LIMIT.kb} KB or ${LIMIT.frame} ms: ${heavy.join(', ')}`)
console.log(`${ids.length} games in ${((performance.now() - from) / 1000).toFixed(0)} s: at most ${Math.max(...all.map((m) => m.kb))} KB and ${Math.max(...all.map((m) => m.frame))} ms`)
if (!only.length) {
  const about = { date: new Date().toISOString().slice(0, 10), machine: `${cpus()[0]!.model}, ${platform()} ${release()}, Node ${process.version}`, slower: SLOWER }
  writeFileSync(join(ROOT, 'measurements.json'), `${JSON.stringify({ about, games }, null, 2)}\n`)
}
