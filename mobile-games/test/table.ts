/** Plays a game without a browser: a fake canvas that checks what is drawn on it, and a clock the test moves. */
import { Fx, Pen, Rng, Sfx, type Ctx, type GameDef, type Lang, type Result } from '../src/engine/index.ts'

/** Which arguments are radii: a browser throws when one is negative. */
const RADII: Record<string, number[]> = { arc: [2], ellipse: [2, 3], roundRect: [4], createRadialGradient: [2, 5], arcTo: [4] }
const COLOR = /^(#([0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})|(rgb|hsl)a?\([\d\s.,%/]+\)|[a-z]+)$/i

/** Takes every canvas call and is as strict as a browser, and stricter: it also refuses what a browser would draw wrongly in silence. */
function canvas(): CanvasRenderingContext2D {
  const check = (name: string, args: unknown[]) => {
    const fail = (why: string) => {
      throw new Error(`${why}: ${name}(${args.join(', ')})`)
    }
    for (const arg of args) if (typeof arg === 'number' && !Number.isFinite(arg)) fail('not a number')
    for (const i of RADII[name] ?? []) if ((args[i] as number) < 0) fail('negative radius')
    if (name === 'fillText' && /undefined|NaN|null|\{\w+\}/.test(String(args[0]))) fail('a hole in the text')
    if ((name === 'fillStyle' || name === 'strokeStyle') && typeof args[0] === 'string' && !COLOR.test(args[0])) fail('no such colour')
  }
  const gradient = {
    addColorStop(at: number, color: string) {
      if (!(at >= 0 && at <= 1) || !COLOR.test(color)) throw new Error(`addColorStop(${at}, ${color})`)
    },
  }
  const values: Record<string, unknown> = { globalAlpha: 1 }
  return new Proxy(values, {
    get(_, name: string) {
      if (name in values) return values[name]
      if (name === 'measureText') return (text: string) => ({ width: text.length * 9 })
      if (name === 'createLinearGradient' || name === 'createRadialGradient') return (...args: unknown[]) => (check(name, args), gradient)
      return (...args: unknown[]) => check(name, args)
    },
    set(_, name: string, value) {
      check(name, [value])
      values[name] = value
      return true
    },
  }) as unknown as CanvasRenderingContext2D
}
Object.assign(globalThis, { document: { createElement: () => ({ getContext: canvas }) } })


export function sit(def: GameDef<any, any>, { lang = 'en' as Lang, level = 1, option = 0, seed = 1, reduced = false } = {}) {
  const fx = new Fx(reduced)
  const pen = new Pen(canvas(), 1)
  const kept = new Map<string, unknown>()
  let timers: { ms: number; then: () => void }[] = []
  const table = {
    result: undefined as Result | undefined,
    said: [] as string[],
    hud: [] as (readonly (readonly [string, string | number])[])[],
    game: undefined as unknown as ReturnType<typeof def.make>,
    /** Lets time pass, in steps of 1/60 s, drawing as it goes. */
    wait(seconds: number, drawEvery = 12) {
      for (let i = 0; i < seconds * 60; i++) {
        for (const timer of timers) timer.ms -= 1000 / 60
        const due = timers.filter((timer) => timer.ms <= 0)
        timers = timers.filter((timer) => timer.ms > 0)
        for (const timer of due) timer.then()
        if (!table.result) table.game.update?.(1 / 60)
        fx.update(1 / 60)
        if (i % drawEvery === 0) {
          table.game.draw(pen)
          fx.draw(pen)
        }
      }
    },
    /** A press and release, as the stage sends it. */
    tap(x: number, y: number) {
      if (table.result) return
      table.game.down?.(x, y, 0)
      if (!table.result) table.game.up?.(x, y, 0, false)
      if (!table.result) table.game.tap?.(x, y)
    },
    drag(x: number, y: number, toX: number, toY: number) {
      if (table.result) return
      table.game.down?.(x, y, 0)
      for (let i = 1; i <= 6 && !table.result; i++) table.game.move?.(x + ((toX - x) * i) / 6, y + ((toY - y) * i) / 6, 0)
      const [dx, dy] = [toX - x, toY - y]
      if (!table.result && Math.max(Math.abs(dx), Math.abs(dy)) > 24) table.game.swipe?.(Math.abs(dx) > Math.abs(dy) ? (dx > 0 ? 'right' : 'left') : dy > 0 ? 'down' : 'up')
      if (!table.result) table.game.up?.(toX, toY, 0, false)
    },
    key(key: string) {
      if (table.result) return
      const used = table.game.key?.(key) === true
      if (!used && key === 'ok') table.tap(180, 320)
      else if (!used && ['left', 'right', 'up', 'down'].includes(key)) table.game.swipe?.(key as 'left')
      if (!table.result) table.game.keyup?.(key)
    },
  }
  const ctx: Ctx = {
    lang,
    t: def.text[lang],
    rng: new Rng(seed),
    sfx: new Sfx(false),
    fx,
    reduced,
    option,
    level,
    best: 0,
    hud: (...items) => void table.hud.push(items),
    say: (text) => void table.said.push(text),
    wake: () => {},
    after: (ms, then) => void timers.push({ ms, then }),
    end: (result) => (table.result ??= result),
    load: (key, fallback) => (kept.has(key) ? (kept.get(key) as typeof fallback) : fallback),
    save: (key, value) => void kept.set(key, value),
  }
  table.game = def.make(ctx)
  return table
}
