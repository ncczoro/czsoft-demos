import { Buttons, define, Grid, HUES, W, word, type Pen } from '../../engine/index.ts'
import { between, COLS, make, pick, ROWS } from './rules.ts'

const CELL = 42

export default define({
  id: 'letter-hunt',
  bg: '#1f3f4a',
  levels: true,
  text: {
    en: {
      title: 'Letter Hunt',
      how: ['Slide across the letters of a hidden word.', 'Or tap its first letter, then its last.'],
      words: 'Words',
      first: 'First letter',
    },
    vi: {
      title: 'Săn Chữ',
      how: ['Trượt qua các chữ cái của từ được giấu.', 'Hoặc chạm chữ đầu, rồi chạm chữ cuối.'],
      words: 'Từ',
      first: 'Chữ đầu',
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    const s = make(lang, ctx.level)
    const grid = new Grid(COLS, ROWS, (W - COLS * CELL) / 2, 62, CELL)
    let from = -1
    let to = -1
    let sliding = false
    let tip = -1
    const found = () => s.words.filter((w) => w.found).length
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [t.words, `${found()}/${s.words.length}`])
    hud()
    const finish = () => {
      const cells = between(from, to)
      from = to = -1
      if (cells.length < 2) return
      const w = pick(s, cells)
      if (!w) return sfx.bad()
      tip = -1
      hud()
      sfx.good(found())
      const hue = HUES[s.words.indexOf(w) % 8]!
      for (const c of w.cells) fx.burst(grid.cx(c), grid.cy(c), hue.light, 4, 80)
      ctx.say(`${w.name}. ${found()}/${s.words.length}`)
      if (found() === s.words.length) ctx.end({ won: true, next: true, title: word(lang, 'solved'), delay: 1000 })
    }
    const buttons = new Buttons().add(word(lang, 'hint'), 120, 582, 120, () => {
      const w = s.words.find((x) => !x.found)!
      tip = w.cells[0]!
      sfx.pick()
      ctx.say(`${w.name}: ${t.first}`)
    }, { key: 'h' })

    const band = (p: Pen, cells: number[], color: string, alpha: number) => {
      const [a, b] = [cells[0]!, cells.at(-1)!]
      p.fade(alpha, () => p.line([grid.cx(a), grid.cy(a), grid.cx(b), grid.cy(b) + 0.01], color, 32))
    }
    return {
      state: s,
      down(x, y) {
        grid.cursor.hide()
        const c = grid.at(x, y)
        if (c < 0) return
        if (from < 0) {
          from = to = c
          sliding = true
          sfx.tap()
        } else to = c
      },
      move(x, y) {
        const c = grid.at(x, y)
        if (from >= 0 && c >= 0 && c !== to) {
          to = c
          sliding = true
          sfx.tone(330 + between(from, to).length * 40, 40, { vol: 0.25 })
        }
      },
      up() {
        // One tap leaves the first letter marked and waits for the last one.
        if (from >= 0 && from !== to) finish()
        else if (!sliding) from = to = -1
        sliding = false
      },
      tap: (x, y) => {
        if (grid.at(x, y) < 0) {
          from = to = -1
          buttons.tap(x, y)
        }
      },
      key(key) {
        if (grid.cursor.key(key)) {
          if (from >= 0) to = grid.here
          return ctx.say(s.letters[grid.here]!), true
        }
        if (key === 'ok') {
          if (from < 0) from = to = grid.here
          else finish()
          sfx.tap()
          return true
        }
        return buttons.key(key)
      },
      draw(p) {
        p.still('paper', (q) => {
          q.sky('#3f7784', '#2c5a67', '#1f3f4a')
          q.rect(8, 58, 344, ROWS * CELL + 12, '#12282f', 16)
          q.rect(8, 54, 344, ROWS * CELL + 12, '#fbf6ea', 16)
          q.text(s.theme, W / 2, 28, 24, '#ffffff', { weight: 800 })
        })
        s.words.forEach((w, i) => w.found && band(p, w.cells, HUES[i % 8]!.face, 0.45))
        if (from >= 0) band(p, between(from, to), '#1f8a9c', 0.4)
        if (tip >= 0) p.circle(grid.cx(tip), grid.cy(tip), 19, '#ffd75e')
        s.letters.forEach((l, i) => p.text(l, grid.cx(i), grid.cy(i), 22, '#22343a'))
        grid.draw(p, 10)
        s.words.forEach((w, i) => {
          const x = 50 + (i % 4) * 87
          const y = 474 + Math.floor(i / 4) * 42
          p.rect(x - 40, y - 16, 80, 32, w.found ? HUES[i % 8]!.face : 'rgb(255 255 255 / 0.12)', 10)
          p.text(w.name, x, y, 15, '#ffffff', { weight: 600, max: 72 })
          if (w.found) p.line([x - 32, y, x + 32, y], 'rgb(255 255 255 / 0.85)', 2)
        })
        buttons.draw(p)
      },
    }
  },
})
