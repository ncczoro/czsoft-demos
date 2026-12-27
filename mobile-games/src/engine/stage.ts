import { Fx } from './fx.ts'
import { Pen } from './pen.ts'
import { Rng } from './rng.ts'
import { Sfx } from './sfx.ts'
import { load, save } from './store.ts'
import { H, W, type Ctx, type Dir, type Game, type GameDef, type GameText, type Lang, type Result } from './types.ts'
import { word, type Word } from './words.ts'

export interface MountOptions {
  lang: Lang
  onClose: () => void
  /** Fixes the random numbers: for tests and posters. */
  seed?: number
}

export interface Mounted {
  /** Stops the game and removes everything it added. */
  unmount(): void
  /** The running game, for tests and posters. */
  game(): Game | undefined
  /** Starts straight away, skipping the opening panel. */
  start(level?: number, option?: number): void
}

type Phase = 'ready' | 'playing' | 'paused' | 'over'

/** Physics and rules run at this rate whatever the screen does. */
const STEP = 1 / 60
/** How far a finger travels before it counts as a swipe, in stage units. */
const SWIPE = 24
const KEYS: Record<string, string> = {
  ArrowLeft: 'left',
  ArrowRight: 'right',
  ArrowUp: 'up',
  ArrowDown: 'down',
  Enter: 'ok',
  ' ': 'ok',
  Backspace: 'back',
}
const ICONS = {
  close: '<path d="M6 6l12 12M18 6L6 18"/>',
  pause: '<path d="M9 6v12M15 6v12"/>',
  sound: '<path d="M4 10v4h3l5 4V6l-5 4zM15.5 9a4 4 0 010 6M18 6.500a7.500 7.500 0 010 11"/>',
  mute: '<path d="M4 10v4h3l5 4V6l-5 4zM16 9.500l5 5M21 9.500l-5 5"/>',
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className: string, parent?: Element, text?: string): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag)
  if (className) node.className = className
  if (text !== undefined) node.textContent = text
  parent?.append(node)
  return node
}

/** Puts a game inside `host`: a bar with the score and buttons, the stage, and panels before and after play. */
export function mount<T extends GameText, S>(host: HTMLElement, def: GameDef<T, S>, options: MountOptions): Mounted {
  const { lang, onClose, seed } = options
  const t = def.text[lang]
  const w = (key: Word) => word(lang, key)
  const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches

  const root = el('div', 'czg', host)
  // The focus ring on the stage is for keyboard users; a finger does not need it.
  root.addEventListener('keydown', () => root.classList.add('keys'))
  root.addEventListener('pointerdown', () => root.classList.remove('keys'))
  root.style.setProperty('--czg-stage', def.bg)
  const bar = el('div', 'czg-bar', root)
  const button = (icon: keyof typeof ICONS, label: string, act: () => void) => {
    const b = el('button', 'czg-icon', bar)
    b.type = 'button'
    b.ariaLabel = label
    b.innerHTML = `<svg viewBox="0 0 24 24" width="24" height="24" aria-hidden="true">${ICONS[icon]}</svg>`
    b.addEventListener('click', act)
    return b
  }
  button('close', w('close'), () => onClose())
  const hudBox = el('dl', 'czg-hud', bar)
  const soundButton = button('sound', w('sound'), () => {
    sfx.on = !sfx.on
    save('*', 'sound', sfx.on)
    showSound()
    if (sfx.on) {
      sfx.unlock()
      sfx.tap()
    }
    if (phase === 'playing') canvas.focus()
  })
  const pauseButton = button('pause', w('pause'), () => pause())

  const box = el('div', 'czg-stage', root)
  const canvas = el('canvas', '', box)
  canvas.tabIndex = 0
  canvas.setAttribute('role', 'application')
  canvas.ariaLabel = `${t.title}. ${t.how.join(' ')}`
  const live = el('p', 'czg-live', box)
  live.ariaLive = 'polite'
  const c = canvas.getContext('2d', { alpha: false })!

  const sfx = new Sfx(load('*', 'sound', true))
  const showSound = () => {
    soundButton.ariaPressed = String(sfx.on)
    soundButton.firstElementChild!.innerHTML = ICONS[sfx.on ? 'sound' : 'mute']
  }
  showSound()

  let phase: Phase = 'ready'
  let game: Game | undefined
  let fx = new Fx(reduced)
  let pen = new Pen(c, 1)
  let panel: HTMLElement | undefined
  let timers: { ms: number; then: () => void }[] = []
  let level = load(def.id, 'level', 1)
  let top = Math.max(level, load(def.id, 'top', 1))
  let option = load(def.id, 'option', 0)
  let frame = 0
  let last = 0
  let rest = 0
  let awake = 0
  let ending = false
  let runs = 0

  /* ---------- Layout ---------- */

  const fit = () => {
    const { width, height } = box.getBoundingClientRect()
    if (!width || !height) return
    const scale = Math.min(width / W, height / H)
    // Three pixels per point is only worth it for still boards; moving games stay at two to keep old phones smooth.
    const ratio = Math.min(devicePixelRatio || 1, game?.live ? 2 : 3)
    const cssWidth = Math.floor(W * scale)
    canvas.style.width = `${cssWidth}px`
    canvas.style.height = `${Math.floor((cssWidth * H) / W)}px`
    canvas.width = Math.round(cssWidth * ratio)
    canvas.height = Math.round((canvas.width * H) / W)
    const k = canvas.width / W
    pen = new Pen(c, k)
    c.setTransform(k, 0, 0, k, 0, 0)
    draw()
  }

  const draw = () => {
    if (!game) {
      pen.rect(0, 0, W, H, def.bg)
      return
    }
    const [dx, dy] = fx.offset()
    c.save()
    if (dx || dy) c.translate(dx, dy)
    game.draw(pen)
    fx.draw(pen)
    c.restore()
  }

  /* ---------- Loop ---------- */

  const tick = (now: number) => {
    frame = requestAnimationFrame(tick)
    // A slow frame is stretched, never skipped, so pieces do not jump through walls.
    const dt = Math.min((now - last) / 1000, 0.1)
    last = now
    if (phase === 'playing') {
      rest += dt
      while (rest >= STEP && phase === 'playing') {
        rest -= STEP
        for (const timer of timers) timer.ms -= STEP * 1000
        const due = timers.filter((timer) => timer.ms <= 0)
        if (due.length) {
          timers = timers.filter((timer) => timer.ms > 0)
          for (const timer of due) timer.then()
        }
        if (!ending) game?.update?.(STEP)
      }
    }
    const busy = fx.active
    fx.update(dt)
    if (game?.live || busy || fx.active || timers.length || now < awake) draw()
    if (phase !== 'playing' && !fx.active && now > awake) sleep()
  }
  const run = () => {
    if (!frame) {
      last = performance.now()
      frame = requestAnimationFrame(tick)
    }
  }
  const sleep = () => {
    cancelAnimationFrame(frame)
    frame = 0
  }
  const wake = (ms = 400) => {
    awake = Math.max(awake, performance.now() + ms)
    run()
  }

  /* ---------- Panels ---------- */

  const show = (title: string, lines: readonly string[], extra?: (panel: HTMLElement) => void) => {
    panel?.remove()
    panel = el('div', 'czg-panel', box)
    panel.setAttribute('role', 'group')
    const card = el('div', 'czg-card', panel)
    const heading = el('h2', '', card, title)
    heading.id = 'czg-title'
    panel.setAttribute('aria-labelledby', heading.id)
    const text = el('div', 'czg-lines', card)
    text.id = 'czg-lines'
    for (const line of lines) el('p', '', text, line)
    extra?.(card)
    const buttons = el('div', 'czg-buttons', card)
    pauseButton.disabled = true
    return (label: string, act: () => void, main = false) => {
      const b = el('button', main ? 'czg-button main' : 'czg-button', buttons, label)
      b.type = 'button'
      b.addEventListener('click', act)
      if (main) {
        b.setAttribute('aria-describedby', text.id)
        b.focus({ preventScroll: true })
      }
    }
  }

  const levelPicker = (card: HTMLElement) => {
    if (!def.levels || top < 2) return
    const row = el('div', 'czg-levels', card)
    const less = el('button', 'czg-icon', row, '−')
    const name = el('output', '', row)
    const more = el('button', 'czg-icon', row, '+')
    less.type = more.type = 'button'
    less.ariaLabel = w('earlier')
    more.ariaLabel = w('later')
    const set = (n: number) => {
      level = Math.max(1, Math.min(top, n))
      name.textContent = `${w('level')} ${level}`
      less.disabled = level === 1
      more.disabled = level === top
    }
    less.addEventListener('click', () => set(level - 1))
    more.addEventListener('click', () => set(level + 1))
    set(level)
  }

  const optionPicker = (card: HTMLElement) => {
    if (!t.options) return
    const set = el('fieldset', 'czg-options', card)
    set.ariaLabel = t.title
    t.options.forEach((name, i) => {
      const label = el('label', '', set)
      const input = el('input', '', label)
      input.type = 'radio'
      input.name = 'czg-option'
      input.checked = i === option
      input.addEventListener('change', () => (option = i))
      el('span', '', label, name)
    })
  }

  const intro = () => {
    phase = 'ready'
    const add = show(t.title, t.how, (card) => {
      optionPicker(card)
      levelPicker(card)
    })
    add(w('start'), () => start(), true)
  }

  const pause = () => {
    if (phase !== 'playing' || ending) return
    phase = 'paused'
    sfx.sleep()
    const add = show(w('paused'), t.how)
    add(
      w('resume'),
      () => {
        phase = 'playing'
        play()
      },
      true,
    )
    add(w('restart'), () => intro())
  }

  const finish = ({ won, title, lines = [], score, next }: Result) => {
    phase = 'over'
    ending = false
    const out = [...lines]
    if (score !== undefined) {
      const best = load(def.id, 'best', 0)
      const better = def.lowest ? !best || score < best : score > best
      if (better) {
        save(def.id, 'best', score)
        out.push(`${w('score')} ${score}`, w('newBest'))
      } else out.push(`${w('score')} ${score} · ${w('best')} ${best}`)
    }
    if (won && next) {
      level++
      top = Math.max(top, level)
      save(def.id, 'level', level)
      save(def.id, 'top', top)
    }
    if (won === true) sfx.win()
    else if (won === false) sfx.lose()
    const add = show(title ?? w(won ? 'won' : 'over'), out)
    add(w(won && next ? 'next' : 'again'), () => start(), true)
    if (t.options) add(w('restart'), () => intro())
    add(w('close'), () => onClose())
  }

  /* ---------- Play ---------- */

  const play = () => {
    panel?.remove()
    panel = undefined
    pauseButton.disabled = false
    sfx.unlock()
    sfx.wake()
    canvas.focus({ preventScroll: true })
    wake()
  }

  const start = (toLevel = level, toOption = option) => {
    level = toLevel
    option = toOption
    if (t.options) save(def.id, 'option', option)
    timers = []
    ending = false
    fingers.clear()
    fx = new Fx(reduced)
    live.textContent = ''
    hudBox.replaceChildren()
    runs++
    const own = fx
    const ctx: Ctx<T> = {
      lang,
      t,
      rng: new Rng(seed === undefined ? (Math.random() * 2 ** 32) >>> 0 : seed + runs - 1),
      sfx,
      fx: own,
      reduced,
      option,
      level,
      best: load(def.id, 'best', 0),
      hud,
      say: (text) => {
        // The same words twice in a row are still news: a changed node makes them read again.
        live.textContent = live.textContent === text ? `${text}\u00a0` : text
      },
      wake,
      after: (ms, then) => {
        timers.push({ ms, then })
        run()
      },
      end: (result) => {
        if (ending || phase !== 'playing') return
        ending = true
        timers.push({ ms: result.delay ?? 700, then: () => finish(result) })
        wake((result.delay ?? 700) + 200)
      },
      load: (key, fallback) => load(def.id, key, fallback),
      save: (key, value) => save(def.id, key, value),
    }
    game = def.make(ctx)
    phase = 'playing'
    rest = 0
    fit()
    play()
  }

  const shown = new Map<string, string>()
  const hud: Ctx['hud'] = (...items) => {
    if (hudBox.childElementCount !== items.length) {
      shown.clear()
      hudBox.replaceChildren(
        ...items.map(() => {
          const item = el('div', '')
          el('dt', '', item)
          el('dd', '', item)
          return item
        }),
      )
    }
    items.forEach(([label, value], i) => {
      const text = `${label}\n${value}`
      if (shown.get(String(i)) === text) return
      shown.set(String(i), text)
      const [dt, dd] = hudBox.children[i]!.children
      dt!.textContent = label
      dd!.textContent = String(value)
    })
  }

  /* ---------- Input ---------- */

  interface Finger {
    n: number
    x: number
    y: number
    fromX: number
    fromY: number
    moved: boolean
  }
  const fingers = new Map<number, Finger>()

  const at = (event: PointerEvent): [number, number] => {
    const r = canvas.getBoundingClientRect()
    return [((event.clientX - r.left) / r.width) * W, ((event.clientY - r.top) / r.height) * H]
  }
  const ready = () => phase === 'playing' && !ending && game

  canvas.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || !ready()) return
    event.preventDefault()
    canvas.focus({ preventScroll: true })
    sfx.unlock()
    const [x, y] = at(event)
    let n = 0
    while ([...fingers.values()].some((f) => f.n === n)) n++
    fingers.set(event.pointerId, { n, x, y, fromX: x, fromY: y, moved: false })
    // A finger that slides off the canvas still belongs to the game.
    try {
      canvas.setPointerCapture(event.pointerId)
    } catch {
      // The pointer is already gone.
    }
    game!.down?.(x, y, n)
    wake()
  })
  canvas.addEventListener('pointermove', (event) => {
    const f = fingers.get(event.pointerId)
    if (!f || !ready()) return
    const [x, y] = at(event)
    game!.move?.(x, y, f.n)
    if (Math.hypot(x - f.x, y - f.y) > 12) f.moved = true
    if (game!.swipe) {
      const dx = x - f.fromX
      const dy = y - f.fromY
      if (Math.max(Math.abs(dx), Math.abs(dy)) > SWIPE) {
        game!.swipe(Math.abs(dx) > Math.abs(dy) ? (dx > 0 ? 'right' : 'left') : dy > 0 ? 'down' : 'up')
        f.fromX = x
        f.fromY = y
        f.moved = true
      }
    }
    wake()
  })
  const lift = (event: PointerEvent, cancelled: boolean) => {
    const f = fingers.get(event.pointerId)
    if (!f) return
    fingers.delete(event.pointerId)
    if (!ready()) return
    const [x, y] = at(event)
    game!.up?.(x, y, f.n, cancelled)
    if (!f.moved && !cancelled && ready()) game!.tap?.(x, y)
    wake()
  }
  canvas.addEventListener('pointerup', (event) => lift(event, false))
  canvas.addEventListener('pointercancel', (event) => lift(event, true))
  // A long press must not open the browser's menu over the game.
  canvas.addEventListener('contextmenu', (event) => event.preventDefault())

  canvas.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      if (phase === 'playing') {
        // The first Escape pauses; the next one, on the panel, closes.
        event.preventDefault()
        event.stopPropagation()
        pause()
      }
      return
    }
    if (event.ctrlKey || event.metaKey || event.altKey || !ready()) return
    const key = KEYS[event.key] ?? (event.key.length === 1 ? event.key.toLowerCase() : '')
    if (!key) return
    sfx.unlock()
    let used = game!.key?.(key) === true
    if (!used && !event.repeat && key === 'ok' && game!.tap) {
      game!.down?.(W / 2, H / 2, 0)
      if (ready()) game!.up?.(W / 2, H / 2, 0, false)
      if (ready()) game!.tap(W / 2, H / 2)
      used = true
    } else if (!used && game!.swipe && ['left', 'right', 'up', 'down'].includes(key)) {
      game!.swipe(key as Dir)
      used = true
    }
    if (used || key in { left: 1, right: 1, up: 1, down: 1, ok: 1 }) event.preventDefault()
    wake()
  })
  canvas.addEventListener('keyup', (event) => {
    const key = KEYS[event.key] ?? event.key.toLowerCase()
    if (ready()) game!.keyup?.(key)
  })

  const onHide = () => {
    if (document.hidden) pause()
  }
  document.addEventListener('visibilitychange', onHide)
  const observer = new ResizeObserver(fit)
  observer.observe(box)
  fit()
  intro()

  return {
    unmount() {
      sleep()
      observer.disconnect()
      document.removeEventListener('visibilitychange', onHide)
      sfx.close()
      game = undefined
      root.remove()
    },
    game: () => game,
    start,
  }
}
