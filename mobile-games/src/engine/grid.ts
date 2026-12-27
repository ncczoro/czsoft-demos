import { Cursor } from './cursor.ts'
import type { Pen } from './pen.ts'

/** A board of equal squares: from a point to a cell and back, with a keyboard cursor. Cells count row by row. */
export class Grid {
  readonly cols: number
  readonly rows: number
  readonly x: number
  readonly y: number
  readonly size: number
  readonly cursor: Cursor

  constructor(cols: number, rows: number, x: number, y: number, size: number) {
    this.cols = cols
    this.rows = rows
    this.x = x
    this.y = y
    this.size = size
    this.cursor = new Cursor(cols, rows, cols >> 1, rows >> 1)
  }

  /** The cell under a point, or -1. */
  at(px: number, py: number): number {
    const cx = Math.floor((px - this.x) / this.size)
    const cy = Math.floor((py - this.y) / this.size)
    return cx >= 0 && cy >= 0 && cx < this.cols && cy < this.rows ? cy * this.cols + cx : -1
  }
  left(i: number): number {
    return this.x + (i % this.cols) * this.size
  }
  top(i: number): number {
    return this.y + Math.floor(i / this.cols) * this.size
  }
  cx(i: number): number {
    return this.left(i) + this.size / 2
  }
  cy(i: number): number {
    return this.top(i) + this.size / 2
  }
  /** The cell the keyboard cursor is on. */
  get here(): number {
    return this.cursor.y * this.cols + this.cursor.x
  }
  draw(p: Pen, r = 8): void {
    this.cursor.draw(p, this.left(this.here), this.top(this.here), this.size, this.size, r)
  }
}

/** The neighbours of a cell, up, right, down and left, that are on the board. */
export function around(i: number, cols: number, rows: number): number[] {
  const x = i % cols
  const y = Math.floor(i / cols)
  const out: number[] = []
  if (y > 0) out.push(i - cols)
  if (x < cols - 1) out.push(i + 1)
  if (y < rows - 1) out.push(i + cols)
  if (x > 0) out.push(i - 1)
  return out
}
