import type { Pen } from './pen.ts'

interface Item {
  label: string
  x: number
  y: number
  w: number
  h: number
  act: () => void
  key?: string
  on?: () => boolean
  off?: () => boolean
}

/** Buttons drawn on the stage, each with a key, for actions such as Undo and Hint. */
export class Buttons {
  private items: Item[] = []

  /** `key` works from the keyboard; `on` shows a switch as pressed; `off` greys the button out. */
  add(label: string, x: number, y: number, w: number, act: () => void, more: { key?: string; h?: number; on?: () => boolean; off?: () => boolean } = {}): this {
    this.items.push({ label, x, y, w, h: 46, act, ...more })
    return this
  }

  tap(x: number, y: number): boolean {
    return this.press((b) => x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h)
  }
  key(key: string): boolean {
    return this.press((b) => b.key === key)
  }
  private press(match: (b: Item) => boolean): boolean {
    const b = this.items.find(match)
    if (!b) return false
    if (!b.off?.()) b.act()
    return true
  }

  draw(p: Pen): void {
    for (const b of this.items) {
      p.fade(b.off?.() ? 0.38 : 1, () => {
        const on = b.on?.()
        p.rect(b.x, b.y, b.w, b.h, on ? '#ffffff' : 'rgb(10 14 22 / 0.55)', 14)
        if (!on) p.frame(b.x, b.y, b.w, b.h, 'rgb(255 255 255 / 0.28)', 1.5, 14)
        p.text(b.label, b.x + b.w / 2, b.y + b.h / 2, 16, on ? '#10151f' : '#ffffff', { weight: 600, max: b.w - 14 })
      })
    }
  }
}
