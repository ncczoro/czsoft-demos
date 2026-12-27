import { Buttons, define, Grid, H, W, word } from '../../engine/index.ts'
import { done, make, sees, write } from './rules.ts'

const CELL = 38
const X = (W - 9 * CELL) / 2
const PAD_Y = 432
const PAD = 38

export default define({
  id: 'sudoku',
  bg: '#1a2230',
  text: {
    en: {
      title: 'Sudoku',
      how: ['Tap a square, then a number.', 'Each row, column and box holds 1 to 9 once.'],
      options: ['Easy', 'Medium', 'Hard'],
      mistakes: 'Mistakes',
      notes: 'Notes',
      erase: 'Erase',
      row: 'row',
      column: 'column',
      empty: 'empty',
    },
    vi: {
      title: 'Sudoku số học',
      how: ['Chạm một ô, rồi chạm một số.', 'Mỗi hàng, cột và khung chứa đủ 1 đến 9, không lặp.'],
      options: ['Dễ', 'Vừa', 'Khó'],
      mistakes: 'Lỗi',
      notes: 'Ghi chú',
      erase: 'Xóa',
      row: 'hàng',
      column: 'cột',
      empty: 'trống',
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    const s = make(ctx.option, ctx.rng)
    const grid = new Grid(9, 9, X, 40, CELL)
    grid.cursor.shown = true
    let time = 0
    let notes = false
    let left = 0
    const clock = () => `${Math.floor(time / 60)}:${String(Math.floor(time % 60)).padStart(2, '0')}`
    const hud = () => ctx.hud([word(lang, 'time'), clock()], [t.mistakes, s.mistakes], [word(lang, 'left'), left])
    const recount = () => {
      left = s.cells.filter((d, i) => d !== s.answer[i]).length
      hud()
    }
    recount()
    const place = (i: number) => `${t.row} ${Math.floor(i / 9) + 1}, ${t.column} ${(i % 9) + 1}: ${s.cells[i] || t.empty}`
    const remaining = (digit: number) => 9 - s.cells.filter((d, i) => d === digit && s.answer[i] === digit).length

    const enter = (digit: number) => {
      const i = grid.here
      if (s.given[i]) return sfx.bad()
      if (notes && digit) {
        if (s.cells[i]) return sfx.bad()
        s.notes[i]! ^= 1 << digit
        return sfx.tap()
      }
      const right = write(s, i, digit)
      recount()
      if (!digit) return sfx.tap()
      if (right) {
        sfx.good(9 - remaining(digit))
        fx.burst(grid.cx(i), grid.cy(i), '#8fd0ff', 7, 80)
      } else {
        sfx.bad()
        fx.shake(3)
      }
      ctx.say(place(i))
      if (done(s)) ctx.end({ won: true, title: word(lang, 'solved'), lines: [`${t.options[ctx.option]} · ${clock()}`, `${t.mistakes} ${s.mistakes}`], delay: 900 })
    }

    const buttons = new Buttons()
      .add(t.notes, 14, 548, 104, () => {
        notes = !notes
        sfx.tap()
      }, { key: 'n', on: () => notes })
      .add(t.erase, 128, 548, 104, () => enter(0), { key: 'back' })
      .add(word(lang, 'hint'), 242, 548, 104, () => {
        // The chosen square if it is open, otherwise the one with the fewest choices.
        let i = grid.here
        if (s.cells[i] === s.answer[i]) {
          const choices = (c: number) => new Set(s.cells.filter((d, o) => d && sees(c, o))).size
          i = s.cells.flatMap((d, c) => (d === s.answer[c] ? [] : [c])).sort((a, b) => choices(b) - choices(a))[0]!
        }
        grid.cursor.x = i % 9
        grid.cursor.y = Math.floor(i / 9)
        const wasNotes = notes
        notes = false
        enter(s.answer[i]!)
        notes = wasNotes
      }, { key: 'h' })

    return {
      state: s,
      update(dt) {
        const before = Math.floor(time)
        time += dt
        if (Math.floor(time) !== before) hud()
      },
      tap(x, y) {
        if (buttons.tap(x, y)) return
        const i = grid.at(x, y)
        if (i >= 0) {
          grid.cursor.x = i % 9
          grid.cursor.y = Math.floor(i / 9)
          sfx.tap()
          return
        }
        if (y > PAD_Y - 6 && y < PAD_Y + 84 && x > X && x < W - X) enter(Math.floor((x - X) / PAD) + 1)
      },
      key(key) {
        if (key >= '1' && key <= '9') return enter(Number(key)), true
        if (key === '0') return enter(0), true
        if (grid.cursor.key(key)) return ctx.say(place(grid.here)), true
        return buttons.key(key)
      },
      draw(p) {
        p.still('desk', (q) => {
          q.sky('#2a3750', '#1a2230')
          q.rect(X - 8, 32, 9 * CELL + 16, 9 * CELL + 20, '#0f1520', 14)
          q.rect(X - 8, 30, 9 * CELL + 16, 9 * CELL + 16, '#fdfaf3', 12)
          for (let b = 0; b < 9; b++) if (b % 2 === 0) q.rect(X + (b % 3) * 3 * CELL, 40 + Math.floor(b / 3) * 3 * CELL, 3 * CELL, 3 * CELL, '#f1ebdc')
        })
        const here = grid.here
        const digit = s.cells[here]
        for (let i = 0; i < 81; i++) {
          if (i === here) p.rect(grid.left(i), grid.top(i), CELL, CELL, '#ffd97a')
          else if (digit && s.cells[i] === digit) p.rect(grid.left(i), grid.top(i), CELL, CELL, '#bcdcf7')
          else if (sees(here, i)) p.rect(grid.left(i), grid.top(i), CELL, CELL, 'rgb(74 144 232 / 0.13)')
        }
        for (let i = 0; i <= 9; i++) {
          const wide = i % 3 ? 1 : 2.5
          const color = i % 3 ? '#c9c0ab' : '#4b4436'
          p.rect(X + i * CELL - wide / 2, 40, wide, 9 * CELL, color)
          p.rect(X, 40 + i * CELL - wide / 2, 9 * CELL, wide, color)
        }
        for (let i = 0; i < 81; i++) {
          const d = s.cells[i]!
          if (d) {
            const wrong = d !== s.answer[i]
            p.text(d, grid.cx(i), grid.cy(i), 23, wrong ? '#c22f26' : s.given[i] ? '#2a261e' : '#1c5fb0', { weight: s.given[i] ? 700 : 600 })
            // Not by colour alone: a wrong number is struck through too.
            if (wrong) p.line([grid.left(i) + 8, grid.top(i) + 29, grid.left(i) + 30, grid.top(i) + 9], '#c22f26', 2)
          } else if (s.notes[i]) {
            for (let n = 1; n <= 9; n++) if (s.notes[i]! & (1 << n)) p.text(n, grid.left(i) + 7 + ((n - 1) % 3) * 12, grid.top(i) + 8 + Math.floor((n - 1) / 3) * 11, 10, '#6b6454', { weight: 600 })
          }
        }
        p.frame(grid.left(here), grid.top(here), CELL, CELL, '#8a5a00', 2.5, 3)
        for (let n = 1; n <= 9; n++) {
          const x = X + (n - 1) * PAD
          const rest = remaining(n)
          p.fade(rest ? 1 : 0.3, () => {
            p.rect(x + 2, PAD_Y + 4, PAD - 4, 74, '#0c111a', 10)
            p.rect(x + 2, PAD_Y, PAD - 4, 74, notes ? '#46597a' : '#31425f', 10)
            p.text(n, x + PAD / 2, PAD_Y + 30, 28, '#ffffff')
            p.text(rest, x + PAD / 2, PAD_Y + 60, 12, '#b5c3da', { weight: 600 })
          })
        }
        buttons.draw(p)
        p.text(place(here), W / 2, H - 22, 13, '#93a2ba', { weight: 500 })
      },
    }
  },
})
