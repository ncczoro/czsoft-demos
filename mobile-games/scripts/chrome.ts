/**
 * Drives a real Chrome over the DevTools protocol, with nothing to install: Node 24 has WebSocket built in.
 * Used by the smoke test (every game is played at phone size) and by the poster script.
 */
import { spawn, type ChildProcess } from 'node:child_process'
import { existsSync, mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const PLACES = [
  process.env.CHROME,
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
]

export interface Screen {
  width: number
  height: number
  scale?: number
  /** Touch events and a phone viewport. */
  mobile?: boolean
}
/** A common phone, with room taken by the browser's own bars. */
export const PHONE: Screen = { width: 390, height: 720, scale: 2, mobile: true }

type Message = Record<string, any>

export class Page {
  /** Closes the tab. */
  close: () => Promise<void> = async () => {}
  /** Exceptions and console errors since the last `goto`. */
  errors: string[] = []
  private socket: WebSocket
  private session: string
  private next = 1
  private waiting = new Map<number, (m: Message) => void>()
  private listeners: ((m: Message) => void)[] = []

  constructor(socket: WebSocket, session: string) {
    this.socket = socket
    this.session = session
  }

  /** Takes a message meant for this page. */
  receive(m: Message): void {
    if (m.id) {
      this.waiting.get(m.id)?.(m)
      this.waiting.delete(m.id)
      return
    }
    if (m.method === 'Runtime.exceptionThrown') this.errors.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text)
    if (m.method === 'Runtime.consoleAPICalled' && m.params.type === 'error') this.errors.push(m.params.args.map((a: Message) => a.value ?? a.description).join(' '))
    for (const listen of this.listeners) listen(m)
  }

  /** Sends a command. It fails after `ms` without an answer, so a stuck page cannot hang a script. */
  send(method: string, params: Message = {}, ms = 15_000): Promise<Message> {
    const id = this.next++
    return new Promise((resolve, reject) => {
      const late = setTimeout(() => {
        this.waiting.delete(id)
        reject(new Error(`${method}: no answer in ${ms} ms`))
      }, ms)
      this.waiting.set(id, (m) => {
        clearTimeout(late)
        if (m.error) reject(new Error(`${method}: ${m.error.message}`))
        else resolve(m.result)
      })
      this.socket.send(JSON.stringify({ id, sessionId: this.session, method, params }))
    })
  }

  once(method: string): Promise<void> {
    return new Promise((resolve) => {
      const listen = (m: Message) => {
        if (m.method !== method) return
        this.listeners = this.listeners.filter((l) => l !== listen)
        resolve()
      }
      this.listeners.push(listen)
    })
  }

  async screen({ width, height, scale = 1, mobile = false }: Screen): Promise<void> {
    await this.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: scale, mobile })
    await this.send('Emulation.setTouchEmulationEnabled', { enabled: mobile })
  }

  async goto(url: string): Promise<void> {
    this.errors = []
    const loaded = this.once('Page.loadEventFired')
    await this.send('Page.navigate', { url })
    await loaded
  }

  /** Runs code in the page and returns its value. */
  async eval<T>(expression: string): Promise<T> {
    const { result, exceptionDetails } = await this.send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text)
    return result.value as T
  }

  async until(expression: string, ms = 8000): Promise<void> {
    const end = Date.now() + ms
    while (!(await this.eval<boolean>(`Boolean(${expression})`))) {
      if (Date.now() > end) throw new Error(`Timed out waiting for: ${expression}`)
      await sleep(30)
    }
  }

  async touch(type: 'touchStart' | 'touchMove' | 'touchEnd', x = 0, y = 0): Promise<void> {
    await this.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [{ x, y }] })
  }
  async tap(x: number, y: number): Promise<void> {
    await this.touch('touchStart', x, y)
    await this.touch('touchEnd')
  }
  async key(key: string): Promise<void> {
    const codes: Record<string, number> = { ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, Enter: 13, ' ': 32, Escape: 27 }
    const text = key.length === 1 ? key : key === 'Enter' ? '\r' : undefined
    await this.send('Input.dispatchKeyEvent', { type: 'keyDown', key, text, windowsVirtualKeyCode: codes[key] ?? key.toUpperCase().charCodeAt(0) })
    await this.send('Input.dispatchKeyEvent', { type: 'keyUp', key, windowsVirtualKeyCode: codes[key] ?? key.toUpperCase().charCodeAt(0) })
  }

  async screenshot(): Promise<Buffer> {
    // Headless Chrome now and then never answers a capture; asking again works.
    for (let tries = 3; ; tries--) {
      try {
        await this.send('Page.bringToFront')
        const { data } = await this.send('Page.captureScreenshot', { format: 'png' }, 1500)
        return Buffer.from(data as string, 'base64')
      } catch (error) {
        if (!tries) throw error
      }
    }
  }
}

export const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms))

export interface Browser {
  page(screen?: Screen): Promise<Page>
  close(): Promise<void>
}

export async function launch(): Promise<Browser> {
  const path = PLACES.find((p) => p && existsSync(p))
  if (!path) throw new Error('No Chrome found. Set CHROME to its path.')
  const profile = mkdtempSync(join(tmpdir(), 'czg-'))
  const chrome: ChildProcess = spawn(
    path,
    ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--no-first-run', '--mute-audio', '--hide-scrollbars', '--autoplay-policy=no-user-gesture-required', ...(process.env.CI ? ['--no-sandbox'] : []), 'about:blank'],
    { stdio: ['ignore', 'ignore', 'pipe'] },
  )
  const url = await new Promise<string>((resolve, reject) => {
    let log = ''
    const late = setTimeout(() => reject(new Error(`Chrome did not start: ${log}`)), 20_000)
    chrome.stderr!.on('data', (chunk) => {
      log += chunk
      const found = /DevTools listening on (ws:\S+)/.exec(log)
      if (!found) return
      // A timer left running would keep Node alive after the work is done.
      clearTimeout(late)
      resolve(found[1]!)
    })
    chrome.on('exit', () => reject(new Error(`Chrome stopped: ${log}`)))
  })
  const socket = new WebSocket(url)
  await new Promise((resolve, reject) => {
    socket.addEventListener('open', resolve)
    socket.addEventListener('error', reject)
  })
  const pages = new Map<string, Page>()
  const waiting = new Map<number, (m: Message) => void>()
  let next = 1
  // One listener for everything: a message belongs to a page, or answers a command to the browser itself.
  socket.addEventListener('message', (event) => {
    const m = JSON.parse(String(event.data)) as Message
    if (m.sessionId) return pages.get(m.sessionId)?.receive(m)
    waiting.get(m.id)?.(m)
    waiting.delete(m.id)
  })
  const send = (method: string, params: Message) =>
    new Promise<Message>((resolve, reject) => {
      const id = next++
      waiting.set(id, (m) => (m.error ? reject(new Error(m.error.message)) : resolve(m.result)))
      socket.send(JSON.stringify({ id, method, params }))
    })

  return {
    async page(screen = PHONE) {
      const { targetId } = await send('Target.createTarget', { url: 'about:blank' })
      const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true })
      const page = new Page(socket, sessionId)
      pages.set(sessionId, page)
      page.close = async () => {
        await send('Target.closeTarget', { targetId })
        pages.delete(sessionId)
      }
      await page.send('Page.enable')
      await page.send('Runtime.enable')
      await page.screen(screen)
      return page
    },
    async close() {
      const gone = new Promise((resolve) => chrome.once('exit', resolve))
      socket.close()
      chrome.kill()
      await gone
      // Helper processes of Chrome may outlive it and hold this pipe open; Node would wait for them.
      chrome.stderr!.destroy()
      rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 })
    },
  }
}
