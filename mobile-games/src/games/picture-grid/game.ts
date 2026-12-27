import { Buttons, define, easeOut, Grid, shade, W, word } from '../../engine/index.ts'
import { PICTURES } from './pictures.ts'
import { clue, column, done, N, row, solve, target, type Mark } from './rules.ts'

const CELL = 27
const X = 80
const Y = 118

export default define({
  id: 'picture-grid',
  bg: '#22303a',
  levels: true,
  text: {
    en: {
      title: 'Picture Grid',
      how: ['Numbers say how many squares in a row are filled, in order.', 'Fill them all and a picture appears.'],
      fill: 'Fill',
      cross: 'Cross out',
      check: 'Check',
      left: 'To fill',
      picture: 'Picture',
      wrong: 'wrong',
      fine: 'No mistakes so far',
      states: ['empty', 'filled', 'crossed out'],
    },
    vi: {
      title: 'Tô Ô Thành Tranh',
      how: ['Các con số cho biết số ô liền nhau được tô, theo thứ tự.', 'Tô đúng hết, bức tranh sẽ hiện ra.'],
      fill: 'Tô',
      cross: 'Gạch',
      check: 'Kiểm tra',
      left: 'Còn',
      picture: 'Tranh',
      wrong: 'ô sai',
      fine: 'Chưa có lỗi nào',
      states: ['trống', 'đã tô', 'đã gạch'],
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    const picture = PICTURES[(ctx.level - 1) % PICTURES.length]!
    const cells = target(ctx.level)
    const s = { marks: Array<Mark>(N * N).fill(0), answer: cells }
    const rows = Array.from({ length: N }, (_, y) => clue(row(cells, y)))
    const cols = Array.from({ length: N }, (_, x) => clue(column(cells, x)))
    const grid = new Grid(N, N, X, Y, CELL)
    const total = cells.filter(Boolean).length
    let tool: Mark = 1
    /** What the finger is painting now, or null when it is up. */
    let paint: Mark | null = null
    let wrong = new Set<number>()
    let won = 0
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [t.left, Math.max(0, total - s.marks.filter((m) => m === 1).length)])
    hud()

    const put = (i: number, mark: Mark) => {
      if (i < 0 || won || s.marks[i] === mark) return
      // A stroke never overwrites the other kind of mark.
      if (mark && s.marks[i]) return
      s.marks[i] = mark
      wrong.delete(i)
      if (mark === 1) sfx.tone(330 + (i % N) * 22, 60, { vol: 0.3 })
      else sfx.tone(210, 40, { vol: 0.2 })
      hud()
      if (!done(cells, s.marks)) return
      paint = null
      fx.tween(900, (k) => (won = Math.max(0.001, easeOut(k))))
      cells.forEach((v, c) => v && ctx.after(c * 6, () => fx.burst(grid.cx(c), grid.cy(c), shade(picture.color, 0.4), 2, 70)))
      ctx.say(picture[lang])
      ctx.end({ won: true, next: true, title: picture[lang], delay: 1900 })
    }
    const say = (i: number) =>
      ctx.say(`${rows[Math.floor(i / N)]!.join(' ')} / ${cols[i % N]!.join(' ')}: ${t.states[s.marks[i]!]}`)

    const buttons = new Buttons()
      .add(`■ ${t.fill}`, 20, 440, 100, () => ((tool = 1), sfx.tap()), { on: () => tool === 1, key: 'f' })
      .add(`✕ ${t.cross}`, 128, 440, 110, () => ((tool = 2), sfx.tap()), { on: () => tool === 2, key: 'x' })
      .add(t.check, 246, 440, 94, () => {
        wrong = new Set(s.marks.flatMap((m, i) => ((m === 1 && !cells[i]) || (m === 2 && cells[i]) ? [i] : [])))
        const text = wrong.size ? `${wrong.size} ${t.wrong}` : t.fine
        fx.note(text, W / 2, 415, '#ffffff', 18)
        ctx.say(text)
        if (wrong.size) sfx.bad()
        else sfx.good()
      }, { key: 'c' })
      .add(word(lang, 'hint'), 120, 506, 120, () => {
        // One more square that follows from the numbers and from what is right so far.
        const right = s.marks.map((m, i) => ((m === 1) === (cells[i] === 1) && m ? m : 0)) as Mark[]
        const known = solve(cells, right)
        const next = known.findIndex((m, i) => m === 1 && s.marks[i] !== 1)
        if (next < 0) return
        s.marks[next] = 0
        put(next, 1)
        fx.burst(grid.cx(next), grid.cy(next), '#ffffff', 8)
      }, { key: 'h' })

    return {
      state: s,
      down(x, y) {
        grid.cursor.hide()
        const i = grid.at(x, y)
        if (i < 0 || won) return
        paint = s.marks[i] ? 0 : tool
        put(i, paint)
      },
      move(x, y) {
        const i = grid.at(x, y)
        if (paint === null || i < 0) return
        // Rubbing out touches only the kind of mark the stroke began on.
        put(i, paint)
      },
      up: () => void (paint = null),
      tap: (x, y) => void buttons.tap(x, y),
      key(key) {
        if (grid.cursor.key(key)) return say(grid.here), true
        if (key === 'ok') return put(grid.here, s.marks[grid.here] ? 0 : tool), say(grid.here), true
        return buttons.key(key)
      },
      draw(p) {
        p.still('paper', (q) => {
          q.sky('#3a505e', '#22303a')
          q.rect(10, 22, 344, Y + N * CELL - 8, '#141d24', 16)
          q.rect(10, 18, 344, Y + N * CELL - 8, '#f7f1e3', 16)
          for (let i = 0; i < N; i++) {
            if (i % 2) continue
            q.rect(X + i * CELL, 28, CELL, Y - 30, '#ebe2cd', 6)
            q.rect(18, Y + i * CELL, X - 20, CELL, '#ebe2cd', 6)
          }
        })
        const same = (a: number[], b: number[]) => a.join() === b.join()
        rows.forEach((runs, y) => {
          const ok = same(clue(row(s.marks, y)), runs)
          runs.forEach((n, i) => p.text(n, X - 12 - (runs.length - 1 - i) * 14, Y + (y + 0.5) * CELL, 15, ok ? '#a99f88' : '#2a261e'))
        })
        cols.forEach((runs, x) => {
          const ok = same(clue(column(s.marks, x)), runs)
          runs.forEach((n, i) => p.text(n, X + (x + 0.5) * CELL, Y - 12 - (runs.length - 1 - i) * 17, 15, ok ? '#a99f88' : '#2a261e'))
        })
        p.rect(X, Y, N * CELL, N * CELL, '#fffdf7')
        s.marks.forEach((m, i) => {
          const x = grid.left(i)
          const y = grid.top(i)
          if (m === 1) p.rect(x + 1.5 * (1 - won), y + 1.5 * (1 - won), CELL - 3 * (1 - won) + won * 0.5, CELL - 3 * (1 - won) + won * 0.5, won ? picture.color : '#2f4454', 4 * (1 - won))
          if (m === 2 && !won) {
            p.line([x + 9, y + 9, x + CELL - 9, y + CELL - 9], '#b0a58d', 2)
            p.line([x + CELL - 9, y + 9, x + 9, y + CELL - 9], '#b0a58d', 2)
          }
          if (wrong.has(i)) p.frame(x + 1, y + 1, CELL - 2, CELL - 2, '#d2382e', 3, 4)
        })
        p.fade(1 - won, () => {
          for (let i = 0; i <= N; i++) {
            const wide = i % 5 ? 1 : 2.5
            const color = i % 5 ? '#d8cdb4' : '#8d8267'
            p.rect(X + i * CELL - wide / 2, Y, wide, N * CELL, color)
            p.rect(X, Y + i * CELL - wide / 2, N * CELL, wide, color)
          }
        })
        grid.draw(p, 4)
        buttons.draw(p)
      },
    }
  },
})
