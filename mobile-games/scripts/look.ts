/**
 * Opens games at phone size and saves pictures, to look at while building.
 *   node scripts/look.ts out.png block-garden "start&seed=3" "tap 60 500; tap 180 200"
 * Several games: node scripts/look.ts out.png a,b,c. Steps: tap x y · drag x y x y · key ArrowLeft · wait ms · js <code>.
 * Points are in stage units (360 × 640).
 */
import { writeFileSync } from 'node:fs'
import { createServer } from 'vite'
import { launch, PHONE, sleep, type Page } from './chrome.ts'

const [out = 'look.png', ids = '', query = 'start&seed=1', steps = ''] = process.argv.slice(2)
// BASE points at a dev server that is already running, which saves starting one for every picture.
const server = process.env.BASE ? undefined : await createServer({ server: { port: 0 }, logLevel: 'error' })
await server?.listen()
const base = process.env.BASE ?? server!.resolvedUrls!.local[0]!
const browser = await launch()
try {
  const shots: string[] = []
  for (const id of ids.split(',')) {
    const page = await browser.page(PHONE)
    await page.goto(`${base}play.html?g=${id}&${query}`)
    await page.until('window.mounted && document.querySelector(".czg canvas").width > 10')
    await sleep(250)
    const box = await page.eval<{ x: number; y: number; k: number }>(
      '(() => { const r = document.querySelector(".czg canvas").getBoundingClientRect(); return { x: r.x, y: r.y, k: r.width / 360 } })()',
    )
    for (const step of steps.split(';').map((s) => s.trim()).filter(Boolean)) await act(page, step, box)
    if (page.errors.length) console.error(`${id}:`, page.errors.slice(0, 3).join('\n'))
    shots.push((await page.screenshot()).toString('base64'))
  }
  if (shots.length === 1) writeFileSync(out, Buffer.from(shots[0]!, 'base64'))
  else {
    // Several games on one sheet, five across.
    const across = Math.min(5, shots.length)
    const w = 300
    const h = Math.round((w * PHONE.height) / PHONE.width)
    const sheet = await browser.page({ width: across * (w + 8), height: Math.ceil(shots.length / across) * (h + 8), scale: 1.4 })
    await sheet.goto('about:blank')
    await sheet.eval(`document.body.style.cssText = 'margin:0;background:#888;display:flex;flex-wrap:wrap;gap:8px'`)
    for (const s of shots) {
      await sheet.eval(`new Promise((ok) => { const i = new Image(); i.onload = ok; i.width = ${w}; i.src = 'data:image/png;base64,${s}'; document.body.append(i) })`)
    }
    writeFileSync(out, await sheet.screenshot())
  }
} finally {
  await browser.close()
  await server?.close()
}

async function act(page: Page, step: string, { x, y, k }: { x: number; y: number; k: number }): Promise<void> {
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
  } else if (name === 'key') await page.key(rest[0] === 'Space' ? ' ' : rest[0]!)
  else if (name === 'wait') await sleep(n[0]!)
  else if (name === 'js') await page.eval(rest.join(' '))
}
