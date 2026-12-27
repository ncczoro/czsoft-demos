import type { Pen } from './pen.ts'

interface Bit {
  x: number
  y: number
  vx: number
  vy: number
  size: number
  life: number
  max: number
  color: string
}
interface Note {
  x: number
  y: number
  text: string
  color: string
  size: number
  life: number
}
interface Tween {
  t: number
  ms: number
  step: (k: number) => void
  done?: () => void
}

export const easeOut = (k: number): number => 1 - (1 - k) ** 3
export const easeInOut = (k: number): number => (k < 0.5 ? 4 * k ** 3 : 1 - (-2 * k + 2) ** 3 / 2)
/** Overshoots a little, then settles. */
export const easeBack = (k: number): number => 1 + 2.7 * (k - 1) ** 3 + 1.7 * (k - 1) ** 2
export const clamp = (v: number, a: number, b: number): number => (v < a ? a : v > b ? b : v)
export const lerp = (a: number, b: number, k: number): number => a + (b - a) * k
/** Moves a towards b at the same speed on any frame rate. */
export const approach = (a: number, b: number, rate: number, dt: number): number =>
  b + (a - b) * Math.exp(-rate * dt)

/** Short effects over the game: bursts, floating numbers, shakes, and the tweens that move pieces. */
export class Fx {
  private bits: Bit[] = []
  private notes: Note[] = []
  private tweens: Tween[] = []
  private jolt = 0
  private reduced: boolean
  /** Effects use their own randomness, so they never change a seeded level. */
  constructor(reduced: boolean) {
    this.reduced = reduced
  }

  get active(): boolean {
    return this.bits.length + this.notes.length + this.tweens.length > 0 || this.jolt > 0
  }
  /** True while pieces are moving: most puzzle games ignore taps until they stop. */
  get moving(): boolean {
    return this.tweens.length > 0
  }

  burst(x: number, y: number, color: string, count = 10, speed = 130): void {
    if (this.reduced) return
    for (let i = 0; i < count && this.bits.length < 160; i++) {
      const a = Math.random() * Math.PI * 2
      const v = speed * (0.35 + Math.random() * 0.65)
      const life = 0.35 + Math.random() * 0.4
      this.bits.push({ x, y, vx: Math.cos(a) * v, vy: Math.sin(a) * v - speed * 0.3, size: 2 + Math.random() * 3.5, life, max: life, color })
    }
  }

  /** A word or number that rises and fades. Kept under reduced motion, without the rise. */
  note(text: string | number, x: number, y: number, color = '#ffffff', size = 20): void {
    this.notes.push({ x, y, text: String(text), color, size, life: 1 })
  }

  shake(power = 5): void {
    if (!this.reduced) this.jolt = Math.max(this.jolt, power)
  }

  /** Calls `step` with 0…1 over `ms`, then `done`. Under reduced motion it jumps to the end. */
  tween(ms: number, step: (k: number) => void, done?: () => void): void {
    if (this.reduced) {
      step(1)
      this.tweens.push({ t: 0, ms: 1, step: () => {}, done })
      return
    }
    step(0)
    this.tweens.push({ t: 0, ms, step, done })
  }

  update(dt: number): void {
    for (const b of this.bits) {
      b.life -= dt
      b.vy += 340 * dt
      b.x += b.vx * dt
      b.y += b.vy * dt
    }
    this.bits = this.bits.filter((b) => b.life > 0)
    for (const n of this.notes) {
      n.life -= dt * 1.25
      if (!this.reduced) n.y -= 34 * dt
    }
    this.notes = this.notes.filter((n) => n.life > 0)
    this.jolt = this.jolt > 0.4 ? this.jolt * Math.exp(-9 * dt) : 0
    const running = this.tweens
    this.tweens = []
    const finished: Tween[] = []
    for (const w of running) {
      w.t += dt * 1000
      w.step(Math.min(1, w.t / w.ms))
      if (w.t < w.ms) this.tweens.push(w)
      else finished.push(w)
    }
    for (const w of finished) w.done?.()
  }

  /** How far to move the whole picture this frame. */
  offset(): [number, number] {
    return this.jolt ? [(Math.random() - 0.5) * this.jolt * 2, (Math.random() - 0.5) * this.jolt * 2] : [0, 0]
  }

  draw(p: Pen): void {
    for (const b of this.bits) p.fade(b.life / b.max, () => p.circle(b.x, b.y, b.size, b.color))
    for (const n of this.notes) p.fade(Math.min(1, n.life * 2), () => p.text(n.text, n.x, n.y, n.size, n.color, { weight: 800 }))
  }

  clear(): void {
    this.bits = []
    this.notes = []
    this.tweens = []
    this.jolt = 0
  }
}
