import type { Pen } from './pen.ts'

/** Lets keyboard and switch users move around a board. It shows only once an arrow key is used. */
export class Cursor {
  x: number
  y: number
  shown = false
  private cols: number
  private rows: number
  constructor(cols: number, rows: number, x = 0, y = 0) {
    this.cols = cols
    this.rows = rows
    this.x = x
    this.y = y
  }

  /** Moves on an arrow key. Returns true when the key was one. The first press only shows the cursor. */
  key(key: string): boolean {
    const d = { left: [-1, 0], right: [1, 0], up: [0, -1], down: [0, 1] }[key]
    if (!d) return false
    if (this.shown) {
      this.x = (this.x + d[0]! + this.cols) % this.cols
      this.y = (this.y + d[1]! + this.rows) % this.rows
    }
    this.shown = true
    return true
  }

  /** Resizes the area, keeping the cursor inside it. */
  fit(cols: number, rows: number): void {
    this.cols = cols
    this.rows = rows
    this.x = Math.min(this.x, cols - 1)
    this.y = Math.min(this.y, rows - 1)
  }

  hide(): void {
    this.shown = false
  }

  /** A two-tone ring that shows on light and dark boards. */
  draw(p: Pen, x: number, y: number, w: number, h: number, r = 8): void {
    if (!this.shown) return
    p.frame(x - 3, y - 3, w + 6, h + 6, '#0b0f17', 5, r + 3)
    p.frame(x - 2, y - 2, w + 4, h + 4, '#ffffff', 2.5, r + 2)
  }
}
