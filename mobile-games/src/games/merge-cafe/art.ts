import { HUES, type Pen } from '../../engine/index.ts'
import type { Item } from './rules.ts'

const CUP = '#fbf4e8'
const CUP_EDGE = '#d8c8ae'
const COFFEE = '#7a4a2a'
const CREAM = '#f3dcb8'
const CRUST = '#d99a4e'
const CRUST_DARK = '#a8682a'

/** Every item is drawn around 0, 0 inside a 40 × 40 square. */
const DRINKS: ((p: Pen) => void)[] = [
  // Beans
  (p) => {
    for (const [x, y, turn] of [[-7, -5, 0.5], [8, 0, -0.4], [-3, 9, 0.2]] as const) {
      p.at(x, y, () => {
        p.oval(0, 0, 9, 6.5, COFFEE)
        p.shape('#4d2c16', (c) => c.ellipse(0, 0, 7.5, 1.4, 0.12, 0, 7))
      }, turn)
    }
  },
  // Espresso
  (p) => {
    p.oval(0, 14, 15, 4, CUP_EDGE)
    p.ring(11, 3, 5, CUP, 3)
    p.shape(CUP, (c) => c.roundRect(-10, -5, 20, 18, [2, 2, 9, 9]))
    p.oval(0, -5, 10, 3.2, COFFEE)
  },
  // Cappuccino with a heart
  (p) => {
    p.oval(0, 14, 19, 5, CUP_EDGE)
    p.ring(15, 2, 6, CUP, 3.5)
    p.shape(CUP, (c) => c.roundRect(-15, -7, 30, 21, [2, 2, 13, 13]))
    p.oval(0, -7, 15, 5.5, COFFEE)
    p.oval(0, -7, 11, 3.8, CREAM)
    p.at(0, -7.5, () => p.heart(0, 0, 4.6, COFFEE), 0, 1, 0.6)
  },
  // Iced coffee
  (p) => {
    p.line([5, -20, 1, 12], HUES[0]!.face, 3)
    p.shape('rgb(255 255 255 / 0.35)', (c) => (c.moveTo(-11, -12), c.lineTo(11, -12), c.lineTo(8, 17), c.lineTo(-8, 17)))
    p.shape(COFFEE, (c) => (c.moveTo(-9.500, -5), c.lineTo(9.500, -5), c.lineTo(7.500, 15), c.lineTo(-7.500, 15)))
    p.shape(CREAM, (c) => (c.moveTo(-9.800, -7), c.lineTo(9.800, -7), c.lineTo(9, 0), c.lineTo(-9, 0)))
    p.at(-3, 6, () => p.rect(-3.5, -3.5, 7, 7, 'rgb(255 255 255 / 0.45)', 2), 0.4)
    p.at(4, 2, () => p.rect(-3, -3, 6, 6, 'rgb(255 255 255 / 0.45)', 2), -0.3)
  },
  // Pour-over pot
  (p) => {
    p.ring(13, 7, 6, CUP_EDGE, 3)
    p.shape('rgb(255 255 255 / 0.4)', (c) => (c.moveTo(-6, -4), c.lineTo(6, -4), c.lineTo(15, 14), c.quadraticCurveTo(15, 18, 10, 18), c.lineTo(-10, 18), c.quadraticCurveTo(-15, 18, -15, 14)))
    p.shape(COFFEE, (c) => (c.moveTo(-10, 5), c.lineTo(10, 5), c.lineTo(14, 13), c.quadraticCurveTo(14, 16.500, 10, 16.500), c.lineTo(-10, 16.500), c.quadraticCurveTo(-14, 16.500, -14, 13)))
    p.poly([-13, -19, 13, -19, 5, -4, -5, -4], CUP)
    p.poly([-9, -17, 9, -17, 4, -8, -4, -8], COFFEE)
  },
  // Sundae
  (p) => {
    p.oval(0, 18, 10, 3, CUP_EDGE)
    p.rect(-2, 9, 4, 9, CUP_EDGE)
    p.circle(-7, -5, 7.5, CREAM)
    p.circle(7, -5, 7.5, HUES[5]!.light)
    p.circle(0, -11, 8, CUP)
    p.circle(1, -19, 3.4, HUES[0]!.face)
    p.shape('rgb(190 225 255 / 0.85)', (c) => (c.moveTo(-15, -3), c.lineTo(15, -3), c.quadraticCurveTo(12, 11, 0, 11), c.quadraticCurveTo(-12, 11, -15, -3)))
    p.line([-9, -9, -4, -13, 1, -9, 6, -13, 10, -9], COFFEE, 2.4)
  },
]
const BAKES: ((p: Pen) => void)[] = [
  // Dough
  (p) => {
    p.oval(0, 8, 14, 9, '#e3cda4')
    p.oval(0, 6, 14, 9, '#f6e6c6')
    p.oval(-4, 2, 5, 2.4, '#fffaf0')
  },
  // Cookie
  (p) => {
    p.circle(0, 2, 14, CRUST_DARK)
    p.circle(0, 0, 14, CRUST)
    for (const [x, y] of [[-5, -5], [5, -3], [-2, 4], [7, 5], [-8, 3]]) p.circle(x!, y!, 2.3, '#5a3318')
  },
  // Loaf
  (p) => {
    p.rect(-18, -3, 36, 18, CRUST_DARK, 9)
    p.rect(-18, -8, 36, 20, CRUST, 10)
    for (const x of [-9, 0, 9]) p.line([x - 3, -4, x + 3, 4], CREAM, 3)
  },
  // Cupcake
  (p) => {
    p.poly([-12, 2, 12, 2, 8, 17, -8, 17], HUES[6]!.face)
    for (const x of [-6, 0, 6]) p.line([x, 4, x * 0.75, 15], HUES[6]!.edge, 1.5)
    p.circle(-7, -1, 8, HUES[5]!.face)
    p.circle(7, -1, 8, HUES[5]!.face)
    p.circle(0, -8, 9, HUES[5]!.light)
    p.circle(0, -17, 3.4, HUES[0]!.face)
  },
  // Ring doughnut
  (p) => {
    p.ring(0, 2, 11, CRUST_DARK, 12)
    p.ring(0, 0, 11, CRUST, 12)
    p.ring(0, -1, 11, HUES[4]!.face, 8)
    for (let i = 0; i < 8; i++) {
      const a = i * 0.8
      p.at(Math.cos(a) * 11, Math.sin(a) * 11 - 1, () => p.rect(-2.2, -0.9, 4.4, 1.8, i % 2 ? '#fff3a8' : '#ffffff', 0.9), a * 2)
    }
  },
  // Celebration cake
  (p) => {
    p.oval(0, 17, 20, 4, CUP_EDGE)
    p.rect(-16, 2, 32, 15, HUES[5]!.face, 3)
    p.rect(-16, 2, 32, 5, CUP, 2.5)
    p.rect(-10, -9, 20, 12, HUES[5]!.light, 3)
    p.rect(-10, -9, 20, 4, CUP, 2)
    for (const x of [-5, 0, 5]) {
      p.rect(x - 1, -17, 2, 8, HUES[3]!.face)
      p.oval(x, -19, 1.7, 2.7, '#ffd34d')
    }
  },
]

export function drawItem(p: Pen, item: Item, x: number, y: number, scale: number): void {
  p.at(x, y, () => (item.chain ? BAKES : DRINKS)[item.rank - 1]!(p), 0, scale)
}

const SKIN = ['#f3cfa8', '#c98d5e', '#8a5a3a', '#e8b98c', '#6b4329', '#dba678']
const HAIR = ['#2c1d16', '#5a3218', '#181310', '#c98f3e', '#22170f', '#7b7b86']
/** A guest's head and shoulders. */
export function drawGuest(p: Pen, guest: number, x: number, y: number, happy: number): void {
  const hue = HUES[(guest * 3 + 1) % 8]!
  p.at(x, y, () => {
    p.shape(hue.edge, (c) => c.roundRect(-22, 14, 44, 26, [16, 16, 0, 0]))
    p.shape(hue.face, (c) => c.roundRect(-20, 14, 40, 26, [15, 15, 0, 0]))
    if (guest % 3 === 1) p.circle(0, 0, 19, HAIR[guest]!)
    p.circle(0, 2, 15, SKIN[guest]!)
    if (guest % 3 === 2) p.shape(HAIR[guest]!, (c) => c.ellipse(0, -7, 16, 11, 0, Math.PI, 0))
    else p.shape(HAIR[guest]!, (c) => (c.arc(0, 0, 16, Math.PI * 1.02, -0.02), c.quadraticCurveTo(4, -9, -16, 0)))
    if (guest % 3 === 0) p.circle(0, -17, 6, HAIR[guest]!)
    p.circle(-5.500, 3, 1.8, '#1b1512')
    p.circle(5.500, 3, 1.8, '#1b1512')
    p.arc(0, 6 - happy * 0.5, 4.5, 0.25, Math.PI - 0.25, '#1b1512', 1.8)
  })
}
