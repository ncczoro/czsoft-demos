/**
 * Takes the pictures of the games that the website shows: posters/en/<id>.webp and posters/vi/<id>.webp, 540 × 960.
 *   npm run build && npm run posters            all games
 *   npm run posters -- sudoku klondike          only these
 */
import { mkdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { PHONE, sleep, type Page } from './chrome.ts'
import { RECIPES } from './recipes.ts'
import { IDS, ROOT, serve, share } from './site.ts'

/** The stage without the bar above it, as a WebP of 540 × 960. */
const PICTURE = `(() => {
  const out = Object.assign(document.createElement('canvas'), { width: 540, height: 960 })
  const c = out.getContext('2d')
  c.imageSmoothingQuality = 'high'
  c.drawImage(document.querySelector('.czg canvas'), 0, 0, 540, 960)
  return out.toDataURL('image/webp', 0.82)
})()`

const only = process.argv.slice(2)
const ids = only.length ? only : IDS
const folder = process.env.OUT ?? join(ROOT, 'posters')
for (const lang of ['en', 'vi']) mkdirSync(join(folder, lang), { recursive: true })
const jobs = ids.flatMap((id) => ['en', 'vi'].map((lang) => ({ id, lang })))
const server = await serve()

const sizes = await share(jobs, Number(process.env.BROWSERS ?? 5), async ({ id, lang }, browser) => {
  const { query = '', steps = '', data, run } = RECIPES[id] ?? {}
  const page = await browser.page(PHONE)
  try {
    // The address may name a seed of its own; the last one would be ignored.
    await page.goto(`${server.url}play.html?g=${id}&lang=${lang}&start&${query}${query.includes('seed=') ? '' : '&seed=1'}`)
    await page.until('window.mounted && document.querySelector(".czg canvas").width > 10')
    await sleep(150)
    if (run) await page.eval(`(${text(run)})(mounted.game().state, mounted.game(), ${JSON.stringify(data?.() ?? null)}) && 0`)
    // Boards are drawn only after input: any key will do.
    await page.key('Backspace')
    for (const step of steps.split(';').map((s) => s.trim()).filter(Boolean)) await act(page, step)
    const webp = await page.eval<string>(PICTURE)
    if (page.errors.length) throw new Error(page.errors[0])
    const picture = Buffer.from(webp.split(',')[1]!, 'base64')
    writeFileSync(join(folder, lang, `${id}.webp`), picture)
    return picture.length
  } catch (error) {
    // The other pictures are still worth having.
    console.error(`✖ ${id} (${lang}): ${(error as Error).message.split('\n')[0]}`)
    process.exitCode = 1
    return 0
  } finally {
    await page.close()
  }
})
server.close()
console.log(`${jobs.length} pictures of ${ids.length} games, ${(sizes.reduce((a, b) => a + b, 0) / 1024).toFixed(0)} KB, the largest ${(Math.max(...sizes) / 1024).toFixed(0)} KB`)

/** A function as text. Written as a method, it needs the word `function` in front to stand alone. */
function text(run: (...args: any[]) => void): string {
  const code = run.toString()
  return /^(async\s+)?(function|\(|\w+\s*=>)/.test(code) ? code : `function ${code}`
}

/** Does one step of a recipe. */
async function act(page: Page, step: string): Promise<void> {
  const { x, y, k } = await page.eval<{ x: number; y: number; k: number }>('(() => { const r = document.querySelector(".czg canvas").getBoundingClientRect(); return { x: r.x, y: r.y, k: r.width / 360 } })()')
  const [name, ...rest] = step.split(' ')
  const n = rest.map(Number)
  if (name === 'tap') await page.tap(x + n[0]! * k, y + n[1]! * k)
  else if (name === 'drag' || name === 'hold') {
    await page.touch('touchStart', x + n[0]! * k, y + n[1]! * k)
    for (let i = 1; i <= 8; i++) {
      await page.touch('touchMove', x + (n[0]! + ((n[2]! - n[0]!) * i) / 8) * k, y + (n[1]! + ((n[3]! - n[1]!) * i) / 8) * k)
      await sleep(16)
    }
    if (name === 'drag') await page.touch('touchEnd')
  } else if (name === 'key') await page.key(rest[0]!)
  else if (name === 'wait') await sleep(n[0]!)
  else throw new Error(`Unknown step: ${step}`)
}
