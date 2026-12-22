/**
 * Turns each receipt page in receipts/ into a JPEG "photo" with headless Chrome, over the DevTools protocol.
 * The longest side is capped at 1600 pixels, the size the web page also scales uploads down to.
 * Needs Google Chrome or Chromium; set CHROME to its path if it is not in the usual place. The photos are
 * committed, so you only need this after changing scripts/make-receipts.ts.
 */
import { spawn } from 'node:child_process'
import { existsSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { tmpdir } from 'node:os'

const root = join(import.meta.dirname, '..')
const MAX_SIDE = 1600

const CANDIDATES = [
  process.env.CHROME,
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
  '/usr/bin/chromium-browser',
]
const chromePath = CANDIDATES.find((p) => p && existsSync(p))
if (!chromePath) throw new Error('Chrome not found. Set CHROME to the path of Chrome or Chromium.')

const port = 9400 + Math.floor(Math.random() * 400)
const chrome = spawn(chromePath, ['--headless=new', `--remote-debugging-port=${port}`, `--user-data-dir=${join(tmpdir(), `receipts-${port}`)}`, 'about:blank'], {
  stdio: 'ignore',
})
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

let targets: { type: string; webSocketDebuggerUrl: string }[] = []
for (let i = 0; i < 50 && !targets.length; i++) {
  try {
    targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json()
  } catch {
    await sleep(200)
  }
}
const ws = new WebSocket(targets.find((t) => t.type === 'page')!.webSocketDebuggerUrl)
await new Promise((r) => ws.addEventListener('open', r, { once: true }))
let id = 0
const pending = new Map<number, (v: Record<string, unknown>) => void>()
ws.addEventListener('message', (m) => {
  const d = JSON.parse(String(m.data)) as { id?: number; result?: Record<string, unknown>; error?: Record<string, unknown> }
  if (d.id && pending.has(d.id)) {
    pending.get(d.id)!(d.result ?? d.error ?? {})
    pending.delete(d.id)
  }
})
const send = (method: string, params: object = {}) =>
  new Promise<Record<string, unknown>>((resolve) => {
    const i = ++id
    pending.set(i, resolve)
    ws.send(JSON.stringify({ id: i, method, params }))
  })
const evaluate = async <T>(expression: string): Promise<T> =>
  ((await send('Runtime.evaluate', { expression, returnByValue: true })) as { result: { value: T } }).result.value

try {
  await send('Page.enable')
  for (const dir of ['tuning', 'holdout']) {
    const folder = join(root, 'receipts', dir)
    for (const file of readdirSync(folder).filter((f) => f.endsWith('.html')).sort()) {
      await send('Emulation.setDeviceMetricsOverride', { width: 900, height: 1400, deviceScaleFactor: 1, mobile: false })
      await send('Page.navigate', { url: pathToFileURL(join(folder, file)).href })
      await sleep(700)
      const box = await evaluate<{ x: number; y: number; width: number; height: number }>(
        `(() => { const r = document.querySelector('.scene').getBoundingClientRect(); return { x: r.left, y: r.top, width: r.width, height: r.height } })()`,
      )
      const scale = Math.min(2, MAX_SIDE / Math.max(box.width, box.height))
      const shot = (await send('Page.captureScreenshot', {
        format: 'jpeg',
        quality: 82,
        captureBeyondViewport: true,
        clip: { ...box, scale },
      })) as { data: string }
      const out = join(folder, file.replace('.html', '.jpg'))
      writeFileSync(out, Buffer.from(shot.data, 'base64'))
      console.log(`${dir}/${file.replace('.html', '.jpg')}  ${Math.round(box.width * scale)}×${Math.round(box.height * scale)}`)
    }
  }
} finally {
  ws.close()
  chrome.kill()
}
