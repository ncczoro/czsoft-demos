import type { Pen } from '../engine/pen.ts'

/** A card is a number: suit × 13 + rank, where rank 0 is the ace and suits are spades, hearts, clubs, diamonds. */
export const suitOf = (card: number): number => Math.floor(card / 13)
export const rankOf = (card: number): number => card % 13
export const isRed = (card: number): boolean => suitOf(card) % 2 === 1
export const RANKS = ['A', '2', '3', '4', '5', '6', '7', '8', '9', '10', 'J', 'Q', 'K']
export const INK = ['#1f2430', '#cf3528'] as const

export function suit(p: Pen, s: number, x: number, y: number, r: number, color: string): void {
  if (s === 1) return p.heart(x, y, r, color)
  if (s === 3) return p.poly([x, y - r, x + r * 0.78, y, x, y + r, x - r * 0.78, y], color)
  if (s === 0) p.shape(color, (c) => {
    c.moveTo(x, y - r)
    c.bezierCurveTo(x + r * 1.5, y + r * 0.1, x + r * 0.7, y + r * 0.95, x, y + r * 0.3)
    c.bezierCurveTo(x - r * 0.7, y + r * 0.95, x - r * 1.5, y + r * 0.1, x, y - r)
  })
  else {
    for (const [dx, dy] of [[0, -0.5], [-0.5, 0.18], [0.5, 0.18]] as const) p.circle(x + dx * r, y + dy * r, r * 0.46, color)
    p.circle(x, y, r * 0.25, color)
  }
  p.poly([x - r * 0.4, y + r, x + r * 0.4, y + r, x, y - r * 0.1], color)
}

export function cardBack(p: Pen, x: number, y: number, w: number, h: number): void {
  p.rect(x, y + 1.5, w, h, 'rgb(0 0 0 / 0.28)', 5)
  p.rect(x, y, w, h, '#ffffff', 5)
  p.rect(x + 2.5, y + 2.5, w - 5, h - 5, '#2f6fb5', 4)
  for (let i = 1; i < 4; i++) p.poly([x + w / 2, y + h / 2 - i * 8, x + w / 2 + i * 5.5, y + h / 2, x + w / 2, y + h / 2 + i * 8, x + w / 2 - i * 5.5, y + h / 2], i % 2 ? '#8fc1ee' : '#2f6fb5')
}

export function cardFace(p: Pen, card: number, x: number, y: number, w: number, h: number): void {
  const ink = INK[isRed(card) ? 1 : 0]
  p.rect(x, y + 1.5, w, h, 'rgb(0 0 0 / 0.28)', 5)
  p.rect(x, y, w, h, '#fffdf8', 5)
  p.frame(x, y, w, h, 'rgb(30 40 60 / 0.35)', 1, 5)
  // Rank and suit fit in the strip that stays visible when cards overlap.
  p.text(RANKS[rankOf(card)]!, x + 13, y + 12, 17, ink, { weight: 800, max: 21 })
  suit(p, suitOf(card), x + w - 11.5, y + 11, 7, ink)
  suit(p, suitOf(card), x + w / 2, y + h * 0.66, w * 0.27, ink)
}
