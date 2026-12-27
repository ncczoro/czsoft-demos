/**
 * Plays every game in a real Chrome at phone size, in both languages: starts it, taps, drags and types,
 * pauses, resumes, turns the phone, closes. Fails on any error, an empty stage, a panel that does not fit,
 * and on words that run off the stage or are too small to read. Then once more with wide letters, because every
 * system brings its own font.
 *   npm run build && npm run smoke            all games
 *   npm run smoke -- sudoku klondike          only these
 */
import { availableParallelism } from 'node:os'
import { Rng } from '../src/engine/rng.ts'
import { PHONE, sleep, type Page, type Screen } from './chrome.ts'
import { IDS, serve, share } from './site.ts'

const only = process.argv.slice(2)
const ids = only.length ? only : IDS
const jobs = ids.flatMap((id) => (['en', 'vi'] as const).map((lang) => ({ id, lang })))
const SMALL: Screen = { width: 320, height: 480, scale: 2, mobile: true }
const SCREENS: Screen[] = [SMALL, { width: 740, height: 340, scale: 2, mobile: true }, { width: 1280, height: 800 }]
const KEYS = ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Enter', ' ', '1', 'a', 'h']

/** Smallest letters on a common phone, in CSS pixels. */
const SMALLEST = 11
/** Among the widest letters a phone or computer may show. */
const WIDE = 'Verdana, "DejaVu Sans", sans-serif'
/** Notes every text that is drawn outside the stage or too small. Runs in the page, before the game. */
const READ = `(() => {
  window.unread = new Set()
  if (new URLSearchParams(location.search).has('wide')) {
    const font = Object.getOwnPropertyDescriptor(CanvasRenderingContext2D.prototype, 'font')
    Object.defineProperty(CanvasRenderingContext2D.prototype, 'font', { ...font, set(v) { font.set.call(this, v.replace(/px .*/, 'px ${WIDE}')) } })
    addEventListener('DOMContentLoaded', () => document.head.append(Object.assign(document.createElement('style'), { textContent: '.czg.czg { font-family: ${WIDE} }' })))
  }
  const fill = CanvasRenderingContext2D.prototype.fillText
  CanvasRenderingContext2D.prototype.fillText = function (text, x, y, max) {
    const wide = Math.min(this.measureText(text).width, max || Infinity)
    const left = this.textAlign === 'center' ? x - wide / 2 : this.textAlign === 'right' ? x - wide : x
    const m = this.getTransform()
    const size = parseFloat(this.font.match(/([\\d.]+)px/)[1])
    const xs = [[left, y], [left + wide, y]].map(([a, b]) => (m.a * a + m.c * b + m.e) / this.canvas.width)
    if (this.globalAlpha > 0.6 && (Math.min(...xs) < -0.004 || Math.max(...xs) > 1.004)) unread.add('"' + text + '" leaves the stage at ' + xs.map((v) => Math.round(v * 360)).join('–'))
    const shown = document.querySelector('.czg canvas')
    const css = size * Math.hypot(m.a, m.b) * (shown.clientWidth / this.canvas.width)
    if (shown.clientWidth > 300 && css < ${SMALLEST}) unread.add('"' + text + '" is ' + css.toFixed(1) + ' px high')
    return fill.apply(this, max === undefined ? [text, x, y] : [text, x, y, max])
  }
})()`

const server = await serve()
const from = performance.now()
const results = await share(jobs, Number(process.env.BROWSERS ?? availableParallelism()), async ({ id, lang }, browser) => {
  const page = await browser.page(PHONE)
  try {
    await play(page, id, lang)
    await page.screen(PHONE)
    await play(page, id, lang, true)
    return page.errors.length ? `${id} (${lang}): ${page.errors[0]}` : ''
  } catch (error) {
    return `${id} (${lang}): ${(error as Error).message}${page.errors.length ? `\n  ${page.errors[0]}` : ''}`
  } finally {
    await page.close()
  }
})
server.close()
const failed = results.filter(Boolean)
for (const line of failed) console.error(`✖ ${line}`)
console.log(`${jobs.length - failed.length} of ${jobs.length} runs passed (${ids.length} games, two languages) in ${((performance.now() - from) / 1000).toFixed(0)} s`)
process.exitCode = failed.length ? 1 : 0

async function play(page: Page, id: string, lang: string, wide = false): Promise<void> {
  const rng = new Rng(id.length * 7 + lang.length)
  if (!wide) await page.send('Page.addScriptToEvaluateOnNewDocument', { source: READ })
  await page.goto(`${server.url}play.html?g=${id}&lang=${lang}&seed=5${wide ? '&wide' : ''}`)
  await page.until('window.mounted && document.querySelector(".czg-button.main")')
  // The opening panel must fit the smallest phone, with its button in view.
  for (const screen of [SMALL, PHONE]) {
    await page.screen(screen)
    await sleep(40)
    const button = await box(page, '.czg-button.main')
    if (button.y < 0 || button.y + button.h > screen.height || button.x < 0 || button.x + button.w > screen.width) throw new Error(`the start button is outside a ${screen.width} × ${screen.height} screen${wide ? ' (wide letters)' : ''}`)
    if (button.h < 44) throw new Error(`the start button is ${button.h} px high`)
  }
  await press(page, '.czg-button.main')
  await page.until('!document.querySelector(".czg-panel")')
  const stage = await box(page, '.czg canvas')
  const spot = (): [number, number] => [stage.x + rng.range(0.04, 0.96) * stage.w, stage.y + rng.range(0.04, 0.96) * stage.h]
  for (let i = 0; i < 12; i++) {
    const [x, y] = spot()
    if (i % 3 === 0) {
      const [x2, y2] = spot()
      await page.touch('touchStart', x, y)
      for (const k of [0.3, 0.7, 1]) await page.touch('touchMove', x + (x2 - x) * k, y + (y2 - y) * k)
      await page.touch('touchEnd')
    } else if (i % 3 === 1) await page.tap(x, y)
    else await page.key(KEYS[(i + id.length) % KEYS.length]!)
    await sleep(25)
  }
  await sleep(120)
  const colours = await page.eval<number>(`(() => {
    const small = Object.assign(document.createElement('canvas'), { width: 36, height: 64 })
    const c = small.getContext('2d')
    c.drawImage(document.querySelector('.czg canvas'), 0, 0, 36, 64)
    const d = c.getImageData(0, 0, 36, 64).data
    const seen = new Set()
    for (let i = 0; i < d.length; i += 4) seen.add((d[i] >> 4) * 256 + (d[i + 1] >> 4) * 16 + (d[i + 2] >> 4))
    return seen.size
  })()`)
  if (colours < 6) throw new Error(`the stage shows only ${colours} colours`)
  const unread = await page.eval<string[]>('[...unread]')
  if (unread.length) throw new Error(`${unread.join('; ')}${wide ? ' (wide letters)' : ''}`)
  if (wide) return
  // Some games are over by now; the others pause and go on.
  if (await page.eval('!document.querySelector(".czg-panel")')) {
    await page.eval('document.querySelector(".czg canvas").focus()')
    await page.key('Escape')
    // A game that ended in this moment shows its result instead.
    await page.until('document.querySelector(".czg-panel .czg-button.main")')
    await press(page, '.czg-button.main')
    await page.until('!document.querySelector(".czg-panel")')
  }
  for (const screen of SCREENS) {
    await page.screen(screen)
    await sleep(60)
    const c = await box(page, '.czg canvas')
    if (c.w < 60 || c.x < -1 || c.y < -1 || c.x + c.w > screen.width + 1 || c.y + c.h > screen.height + 1) throw new Error(`the stage does not fit ${screen.width} × ${screen.height}: ${JSON.stringify(c)}`)
    if (await page.eval('document.documentElement.scrollWidth > innerWidth')) throw new Error(`${screen.width} wide scrolls sideways`)
  }
  await page.eval('mounted.unmount()')
  await sleep(40)
  if (await page.eval('document.querySelector(".czg")')) throw new Error('something is left behind after closing')
}

async function box(page: Page, selector: string): Promise<{ x: number; y: number; w: number; h: number }> {
  return page.eval(`(() => { const r = document.querySelector('${selector}').getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height } })()`)
}
async function press(page: Page, selector: string): Promise<void> {
  const { x, y, w, h } = await box(page, selector)
  await page.tap(x + w / 2, y + h / 2)
}
