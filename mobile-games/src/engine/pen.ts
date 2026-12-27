import { H, W } from './types.ts'

/** A colour with its shaded edge and its light, so every raised piece in every game is lit the same way. */
export interface Hue {
  face: string
  edge: string
  light: string
}

const hue = (face: string, edge: string, light: string): Hue => ({ face, edge, light })

/** Eight piece colours that stay apart for most colour-blind players; `mark` adds a shape to each as well. */
export const HUES: readonly Hue[] = [
  hue('#e5534b', '#9f2d27', '#ffa49d'), // 0 red
  hue('#f2a93b', '#ad6c0c', '#ffdb9c'), // 1 amber
  hue('#3fae6a', '#1f7040', '#9be3b6'), // 2 green
  hue('#4a90e8', '#225cab', '#a9d0ff'), // 3 blue
  hue('#9a6be8', '#6039a8', '#d3bcff'), // 4 violet
  hue('#ee7fb3', '#ac4577', '#ffc8df'), // 5 pink
  hue('#23b5b5', '#0c7476', '#96eaea'), // 6 teal
  hue('#cfae84', '#8f6f47', '#f1dcc0'), // 7 sand
]

export const FONT = 'system-ui, -apple-system, "Segoe UI", Roboto, sans-serif'

export interface TextStyle {
  align?: CanvasTextAlign
  weight?: number
  /** Shrinks the text to fit this width. */
  max?: number
}

/** Mixes a #rrggbb colour with white (k > 0) or black (k < 0). */
export function shade(color: string, k: number): string {
  const n = parseInt(color.slice(1), 16)
  const to = k > 0 ? 255 : 0
  const mix = (v: number) => Math.round(v + (to - v) * Math.abs(k))
  return `rgb(${mix(n >> 16)} ${mix((n >> 8) & 255)} ${mix(n & 255)})`
}

/** A small drawing vocabulary over Canvas 2D, in stage units (360 × 640). */
export class Pen {
  readonly c: CanvasRenderingContext2D
  /** Stage units to pixels. */
  private k: number
  private layers = new Map<string, HTMLCanvasElement>()

  constructor(c: CanvasRenderingContext2D, k: number) {
    this.c = c
    this.k = k
  }

  /** A full-stage picture drawn once and reused: skies, boards, tables. */
  still(key: string, draw: (p: Pen) => void): void {
    let layer = this.layers.get(key)
    if (!layer) {
      layer = document.createElement('canvas')
      layer.width = Math.round(W * this.k)
      layer.height = Math.round(H * this.k)
      const c = layer.getContext('2d')!
      c.scale(this.k, this.k)
      draw(new Pen(c, this.k))
      this.layers.set(key, layer)
      // A full-stage layer is several megabytes on a phone: keep the newest few.
      if (this.layers.size > 4) this.layers.delete(this.layers.keys().next().value!)
    }
    this.c.drawImage(layer, 0, 0, W, H)
  }

  /** Fills the stage from top to bottom through the given colours. */
  sky(...colors: string[]): void {
    const g = this.c.createLinearGradient(0, 0, 0, H)
    colors.forEach((color, i) => g.addColorStop(i / Math.max(1, colors.length - 1), color))
    this.c.fillStyle = g
    this.c.fillRect(0, 0, W, H)
  }

  rect(x: number, y: number, w: number, h: number, color: string, r = 0): void {
    const { c } = this
    c.fillStyle = color
    if (r > 0) {
      c.beginPath()
      c.roundRect(x, y, w, h, Math.max(0, Math.min(r, w / 2, h / 2)))
      c.fill()
    } else c.fillRect(x, y, w, h)
  }

  /** An outlined rectangle, drawn inside its bounds. */
  frame(x: number, y: number, w: number, h: number, color: string, width = 2, r = 0): void {
    const { c } = this
    c.strokeStyle = color
    c.lineWidth = width
    c.beginPath()
    c.roundRect(x + width / 2, y + width / 2, w - width, h - width, Math.max(0, r - width / 2))
    c.stroke()
  }

  circle(x: number, y: number, r: number, color: string): void {
    const { c } = this
    c.fillStyle = color
    c.beginPath()
    c.arc(x, y, Math.max(0, r), 0, Math.PI * 2)
    c.fill()
  }

  oval(x: number, y: number, rx: number, ry: number, color: string, turn = 0): void {
    const { c } = this
    c.fillStyle = color
    c.beginPath()
    c.ellipse(x, y, Math.max(0, rx), Math.max(0, ry), turn, 0, Math.PI * 2)
    c.fill()
  }

  /** Part of a circle's outline, from angle a to b in radians. */
  arc(x: number, y: number, r: number, a: number, b: number, color: string, width = 2): void {
    const { c } = this
    c.strokeStyle = color
    c.lineWidth = width
    c.lineCap = 'round'
    c.beginPath()
    c.arc(x, y, Math.max(0, r), a, b)
    c.stroke()
  }

  ring(x: number, y: number, r: number, color: string, width = 2): void {
    this.arc(x, y, r, 0, Math.PI * 2, color, width)
  }

  /** Straight lines through the points x, y, x, y… */
  line(points: readonly number[], color: string, width = 2, closed = false): void {
    const { c } = this
    c.strokeStyle = color
    c.lineWidth = width
    c.lineCap = 'round'
    c.lineJoin = 'round'
    this.trace(points, closed)
    c.stroke()
  }

  poly(points: readonly number[], color: string): void {
    this.c.fillStyle = color
    this.trace(points, true)
    this.c.fill()
  }

  private trace(points: readonly number[], closed: boolean): void {
    const { c } = this
    c.beginPath()
    c.moveTo(points[0]!, points[1]!)
    for (let i = 2; i < points.length; i += 2) c.lineTo(points[i]!, points[i + 1]!)
    if (closed) c.closePath()
  }

  /** Any other shape: `draw` builds the path. */
  shape(color: string, draw: (c: CanvasRenderingContext2D) => void): void {
    this.c.fillStyle = color
    this.c.beginPath()
    draw(this.c)
    this.c.fill()
  }

  star(x: number, y: number, r: number, color: string, points = 5, inner = 0.46, turn = 0): void {
    const path: number[] = []
    for (let i = 0; i < points * 2; i++) {
      const a = turn - Math.PI / 2 + (i * Math.PI) / points
      const d = i % 2 ? r * inner : r
      path.push(x + Math.cos(a) * d, y + Math.sin(a) * d)
    }
    this.poly(path, color)
  }

  /** Light that fades to nothing at `r`. The colour must be `#rrggbb`. */
  glow(x: number, y: number, r: number, color: string): void {
    const { c } = this
    const light = c.createRadialGradient(x, y, 0, x, y, r)
    light.addColorStop(0, color)
    light.addColorStop(1, `${color}00`)
    c.fillStyle = light
    c.fillRect(x - r, y - r, r * 2, r * 2)
  }

  heart(x: number, y: number, r: number, color: string): void {
    this.shape(color, (c) => {
      c.moveTo(x, y + r * 0.9)
      c.bezierCurveTo(x - r * 1.5, y - r * 0.1, x - r * 0.8, y - r * 1.1, x, y - r * 0.35)
      c.bezierCurveTo(x + r * 0.8, y - r * 1.1, x + r * 1.5, y - r * 0.1, x, y + r * 0.9)
    })
  }

  text(text: string | number, x: number, y: number, size: number, color: string, style: TextStyle = {}): void {
    const { c } = this
    const { align = 'center', weight = 700, max } = style
    c.font = `${weight} ${size}px ${FONT}`
    c.textAlign = align
    c.textBaseline = 'middle'
    c.fillStyle = color
    const s = String(text)
    if (max) {
      const w = c.measureText(s).width
      if (w > max) c.font = `${weight} ${(size * max) / w}px ${FONT}`
    }
    // Digits and capitals sit slightly high on the middle line; this centres them by eye.
    c.fillText(s, x, y + size * 0.05)
  }

  /** Text broken into lines that fit `width`, centred on y. Returns the number of lines. */
  lines(text: string, x: number, y: number, width: number, size: number, color: string, style: TextStyle = {}): number {
    const { c } = this
    c.font = `${style.weight ?? 700} ${size}px ${FONT}`
    const out: string[] = []
    let line = ''
    for (const word of text.split(' ')) {
      const longer = line ? `${line} ${word}` : word
      if (line && c.measureText(longer).width > width) {
        out.push(line)
        line = word
      } else line = longer
    }
    out.push(line)
    out.forEach((l, i) => this.text(l, x, y + (i - (out.length - 1) / 2) * size * 1.25, size, color, style))
    return out.length
  }

  /** A raised piece: face, shaded edge below, a line of light on top. */
  tile(x: number, y: number, w: number, h: number, hue: Hue, r = 8, lift = 4): void {
    this.rect(x, y + lift, w, h, hue.edge, r)
    this.rect(x, y, w, h, hue.face, r)
    this.c.globalAlpha *= 0.6
    this.rect(x + r * 0.7, y + 2.5, Math.max(0, w - r * 1.4), 2, hue.light, 1)
    this.c.globalAlpha /= 0.6
  }

  /** A round raised piece. */
  disc(x: number, y: number, r: number, hue: Hue, lift = 3): void {
    this.circle(x, y + lift, r, hue.edge)
    this.circle(x, y, r, hue.face)
    this.arc(x, y, r * 0.78, Math.PI * 1.15, Math.PI * 1.55, hue.light, Math.max(1.2, r * 0.1))
  }

  /** A shape for each colour, so no game depends on colour alone (WCAG 1.4.1). */
  mark(kind: number, x: number, y: number, r: number, color: string): void {
    switch (kind % 8) {
      case 0:
        return this.circle(x, y, r * 0.8, color)
      case 1:
        return this.poly([x, y - r, x + r * 0.95, y + r * 0.75, x - r * 0.95, y + r * 0.75], color)
      case 2:
        return this.rect(x - r * 0.75, y - r * 0.75, r * 1.5, r * 1.5, color, r * 0.2)
      case 3:
        return this.star(x, y, r * 1.1, color)
      case 4:
        return this.poly([x, y - r * 1.1, x + r * 0.85, y, x, y + r * 1.1, x - r * 0.85, y], color)
      case 5:
        return this.heart(x, y, r, color)
      case 6:
        this.rect(x - r, y - r * 0.3, r * 2, r * 0.6, color, r * 0.15)
        return this.rect(x - r * 0.3, y - r, r * 0.6, r * 2, color, r * 0.15)
      default:
        return this.ring(x, y, r * 0.65, color, r * 0.45)
    }
  }

  /** Draws with the origin moved to x, y, then turned and scaled. */
  at(x: number, y: number, draw: () => void, turn = 0, scale = 1, scaleY = scale): void {
    const { c } = this
    c.save()
    c.translate(x, y)
    if (turn) c.rotate(turn)
    if (scale !== 1 || scaleY !== 1) c.scale(scale, scaleY)
    draw()
    c.restore()
  }

  fade(alpha: number, draw: () => void): void {
    const { c } = this
    c.save()
    c.globalAlpha *= Math.max(0, Math.min(1, alpha))
    draw()
    c.restore()
  }

  clip(x: number, y: number, w: number, h: number, r: number, draw: () => void): void {
    const { c } = this
    c.save()
    c.beginPath()
    c.roundRect(x, y, w, h, r)
    c.clip()
    draw()
    c.restore()
  }
}
