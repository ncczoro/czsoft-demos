import { define, HUES, lerp, Rng, W, word, type Pen } from '../../engine/index.ts'
import { COLS, pace, ROWS, start, step, turn } from './rules.ts'

const CELL = 24
const X = (W - COLS * CELL) / 2
const Y = 64
const cx = (i: number) => X + ((i % COLS) + 0.5) * CELL
const cy = (i: number) => Y + (Math.floor(i / COLS) + 0.5) * CELL

export default define({
  id: 'garden-snake',
  bg: '#2f5d3a',
  text: {
    en: {
      title: 'Garden Snake',
      how: ['Swipe to turn the caterpillar.', 'Eat leaves to grow. Do not bite yourself.'],
      options: ['Fence', 'Open edges'],
      length: 'Length',
      turn: { left: 'left', right: 'right', up: 'up', down: 'down' } as Record<string, string>,
    },
    vi: {
      title: 'Sâu Ăn Lá',
      how: ['Vuốt để đổi hướng chú sâu.', 'Ăn lá để dài ra. Đừng cắn vào mình.'],
      options: ['Có hàng rào', 'Đi xuyên mép'],
      length: 'Dài',
      turn: { left: 'trái', right: 'phải', up: 'lên', down: 'xuống' } as Record<string, string>,
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(ctx.option === 1, rng)
    let clock = -0.6
    let tail = s.body.at(-1)!
    let chew = 0
    const hud = () => ctx.hud([word(lang, 'score'), s.score], [t.length, s.body.length], [word(lang, 'best'), Math.max(ctx.best, s.score)])
    hud()
    const leaf = (p: Pen, x: number, y: number, r: number) =>
      p.at(x, y, () => {
        p.shape('#c8e85a', (c) => (c.moveTo(-r, r * 0.8), c.bezierCurveTo(-r * 1.2, -r * 0.8, r * 0.2, -r * 1.2, r, -r * 0.9), c.bezierCurveTo(r * 1.1, r * 0.3, r * 0.4, r * 1.2, -r, r * 0.8)))
        p.line([-r * 1.1, r, r * 0.6, -r * 0.55], '#5d8a1c', 1.8)
      })
    return {
      state: s,
      live: true,
      swipe: (dir) => turn(s, dir),
      update(dt) {
        clock += dt
        chew = Math.max(0, chew - dt * 5)
        if (clock < pace(s)) return
        clock -= pace(s)
        tail = s.body.at(-1)!
        const got = step(s, rng)
        if (got) {
          chew = 1
          sfx.good(got === 'bonus' ? 8 : (s.eaten % 6) + 1)
          fx.burst(cx(s.body[0]!), cy(s.body[0]!), got === 'bonus' ? HUES[5]!.light : '#d9f59a', 10)
          hud()
          ctx.say(`${word(lang, 'score')} ${s.score}`)
        }
        if (s.over) {
          sfx.hit()
          fx.shake(7)
          ctx.end({ score: s.score, lines: [`${t.length} ${s.body.length}`] })
        }
      },
      draw(p) {
        p.still('garden', (q) => {
          q.sky('#4f8f55', '#2f5d3a')
          q.rect(X - 10, Y - 10, COLS * CELL + 20, ROWS * CELL + 24, '#1d3b25', 14)
          q.rect(X - 10, Y - 12, COLS * CELL + 20, ROWS * CELL + 22, s.open ? '#5d9a5f' : '#b98a5a', 14)
          if (!s.open) for (let x = X - 4; x < W - X; x += 16) for (const y of [Y - 13, Y + ROWS * CELL - 3]) q.rect(x, y, 10, 14, '#d4a876', 3)
          q.rect(X, Y, COLS * CELL, ROWS * CELL, '#7dbb62')
          for (let i = 0; i < COLS * ROWS; i++) if ((i % COLS + Math.floor(i / COLS)) % 2) q.rect(X + (i % COLS) * CELL, Y + Math.floor(i / COLS) * CELL, CELL, CELL, '#75b35b')
          const r = new Rng(6)
          for (let i = 0; i < 26; i++) q.circle(r.range(X, W - X), r.range(Y, Y + ROWS * CELL), 1.8, '#a9dc86')
        })
        leaf(p, cx(s.food), cy(s.food), 9 + Math.sin(performance.now() / 260) * (ctx.reduced ? 0 : 0.8))
        if (s.bonus) {
          const [x, y] = [cx(s.bonus.cell), cy(s.bonus.cell)]
          for (let i = 0; i < 6; i++) p.circle(x + Math.cos(i * 1.047) * 6.5, y + Math.sin(i * 1.047) * 6.5, 5, HUES[5]!.face)
          p.circle(x, y, 4.5, '#ffd75e')
          p.arc(x, y, 15, -Math.PI / 2, -Math.PI / 2 + (s.bonus.left / 45) * Math.PI * 2, '#ffffff', 2.5)
        }
        // Each part slides from the cell of the part behind it; over an open edge it jumps.
        const k = Math.max(0, Math.min(1, clock / pace(s)))
        for (let i = s.body.length - 1; i >= 0; i--) {
          const here = s.body[i]!
          const from = i + 1 < s.body.length ? s.body[i + 1]! : tail
          const near = Math.abs((here % COLS) - (from % COLS)) + Math.abs(Math.floor(here / COLS) - Math.floor(from / COLS)) < 2
          const x = near ? lerp(cx(from), cx(here), k) : cx(here)
          const y = near ? lerp(cy(from), cy(here), k) : cy(here)
          const r = i ? Math.max(7, 11.5 - i * 0.06) : 13 + chew * 2
          p.circle(x, y + 2.5, r, '#a35d10')
          p.circle(x, y, r, i ? (i % 2 ? '#f7b63c' : '#ffd36b') : '#f08a2c')
          if (i) continue
          p.at(x, y, () => {
            for (const side of [-1, 1]) {
              p.line([6, side * 6, 13, side * 11], '#5a3208', 2)
              p.circle(14, side * 12, 2.4, '#5a3208')
              p.circle(5, side * 5.500, 3.6, '#ffffff')
              p.circle(6.2, side * 5.500, 1.9, '#2a1a08')
            }
          }, { right: 0, down: Math.PI / 2, left: Math.PI, up: -Math.PI / 2 }[s.dir])
        }
      },
    }
  },
})
