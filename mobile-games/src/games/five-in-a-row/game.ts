import { Cursor, define, Grid, H, Rng, W, word, type Pen } from '../../engine/index.ts'
import { duel } from '../../shared/duel.ts'
import { COLS, free, ROWS, rules, start } from './rules.ts'

const SIZE = 38
const grid = new Grid(COLS, ROWS, (W - COLS * SIZE) / 2, 96, SIZE)

export default define({
  id: 'five-in-a-row',
  bg: '#d8c7a0',
  text: {
    en: {
      title: 'Five in a Row',
      how: ['Take turns placing a stone. Five in a row wins: across, down or slanting.'],
      options: ['Easy', 'Hard', 'Two players'],
      red: 'Red',
      blue: 'Blue',
      think: 'Thinking…',
      row: 'row',
      col: 'column',
    },
    vi: {
      title: 'Cờ Caro Năm Quân',
      how: ['Hai bên lần lượt đặt quân. Năm quân liền nhau là thắng: ngang, dọc hoặc chéo.'],
      options: ['Dễ', 'Khó', 'Hai người'],
      red: 'Đỏ',
      blue: 'Xanh',
      think: 'Đang nghĩ…',
      row: 'hàng',
      col: 'cột',
    },
  },
  make(ctx) {
    const { fx, sfx, t, lang } = ctx
    const cursor = new Cursor(COLS, ROWS, 4, 5)
    let grown = 1
    const d = duel(ctx, rules, start(), {
      names: [t.red, t.blue],
      budget: [12, 2600],
      slip: 0.25,
      describe: (cell) => `${t.row} ${Math.floor(cell / COLS) + 1}, ${t.col} ${(cell % COLS) + 1}`,
      moved(cell, before, after) {
        sfx.tone(before.turn ? 330 : 440, 70, { type: 'sine', vol: 0.4 })
        fx.tween(150, (k) => (grown = k))
        hud()
        if (after.five) after.five.forEach((c, i) => ctx.after(150 + i * 110, () => {
          sfx.good(i * 2)
          fx.burst(grid.cx(c), grid.cy(c), '#fff1a8', 14, 140)
        }))
        return after.five ? 700 : 150
      },
    })
    const hud = () => ctx.hud([word(lang, 'moves'), d.s.count])
    hud()
    const put = (cell: number) => {
      if (d.open && free(d.s, cell)) d.play(cell)
      else if (d.open && cell >= 0) sfx.bad()
    }
    const mark = (p: Pen, side: 0 | 1, x: number, y: number, k = 1) => {
      const r = 11.5 * k
      if (side) {
        p.ring(x, y + 1.5, r, 'rgb(20 40 80 / 0.25)', 5.5 * k)
        p.ring(x, y, r, '#2f6fd0', 5.5 * k)
      } else {
        p.line([x - r, y - r + 1.5, x + r, y + r + 1.5], 'rgb(80 20 10 / 0.25)', 6 * k)
        p.line([x + r, y - r + 1.5, x - r, y + r + 1.5], 'rgb(80 20 10 / 0.25)', 6 * k)
        p.line([x - r, y - r, x + r, y + r], '#d8443c', 6 * k)
        p.line([x + r, y - r, x - r, y + r], '#d8443c', 6 * k)
      }
    }
    return {
      state: d,
      tap(x, y) {
        cursor.hide()
        put(grid.at(x, y))
      },
      key(key) {
        if (cursor.key(key)) return true
        if (key === 'ok' && cursor.shown) return put(cursor.y * COLS + cursor.x), true
        return false
      },
      draw(p) {
        p.still('paper', (q) => {
          q.sky('#e9dcbd', '#d8c7a0')
          q.rect(grid.x - 7, grid.y - 3, COLS * SIZE + 14, ROWS * SIZE + 16, 'rgb(70 50 20 / 0.22)', 12)
          q.rect(grid.x - 7, grid.y - 7, COLS * SIZE + 14, ROWS * SIZE + 14, '#fffdf6', 12)
          const r = new Rng(3)
          // Squared paper with a slightly uneven hand.
          for (let i = 0; i <= COLS; i++) q.line([grid.x + i * SIZE, grid.y, grid.x + i * SIZE + r.range(-0.6, 0.6), grid.y + ROWS * SIZE], '#a9c0d8', i % COLS ? 1.3 : 2)
          for (let i = 0; i <= ROWS; i++) q.line([grid.x, grid.y + i * SIZE, grid.x + COLS * SIZE, grid.y + i * SIZE + r.range(-0.6, 0.6)], '#a9c0d8', i % ROWS ? 1.3 : 2)
        })
        const s = d.s
        if (s.last >= 0) p.rect(grid.left(s.last) + 2, grid.top(s.last) + 2, SIZE - 4, SIZE - 4, '#fdeeb5', 5)
        for (const c of s.five ?? []) p.rect(grid.left(c) + 2, grid.top(c) + 2, SIZE - 4, SIZE - 4, '#ffd766', 5)
        s.at.forEach((side, cell) => side !== -1 && mark(p, side, grid.cx(cell), grid.cy(cell), cell === s.last ? grown : 1))
        cursor.draw(p, grid.x + cursor.x * SIZE + 2, grid.y + cursor.y * SIZE + 2, SIZE - 4, SIZE - 4, 6)
        for (const side of [0, 1] as const) {
          const x = side ? W - 92 : 92
          const active = s.turn === side && rules.winner(s) === null
          p.rect(x - 78, 28, 156, 44, active ? '#ffffff' : 'rgb(255 255 255 / 0.3)', 22)
          if (active) p.frame(x - 78, 28, 156, 44, side ? '#2f6fd0' : '#d8443c', 3, 22)
          mark(p, side, x - 54, 50, 0.8)
          p.text(d.name(side), x + 12, 51, 17, active ? '#3a2c14' : '#8a7850', { max: 104 })
        }
        const wait = !d.open && s.turn === 1 && d.name(1) === word(lang, 'ai') && rules.winner(s) === null
        p.text(wait ? t.think : d.name(s.turn) === word(lang, 'you') ? word(lang, 'turn') : d.name(s.turn), W / 2, H - 62, 18, '#5b4a24', { weight: 600 })
      },
    }
  },
})
