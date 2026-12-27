import { Buttons, define, Grid, W, word } from '../../engine/index.ts'
import { clashes, done, DOT, EMPTY, make, STAR } from './rules.ts'

/** Nine light room colours; thick walls show the rooms without them. */
const ROOMS = ['#f7b7ae', '#fbd89a', '#b9e3bd', '#b3d3f7', '#d3c2f5', '#f8c4de', '#a9e2e0', '#e8d3b0', '#d5dbe3']

export default define({
  id: 'star-rooms',
  bg: '#2b2440',
  levels: true,
  text: {
    en: {
      title: 'Star Rooms',
      how: ['One star in each row, each column and each room.', 'Stars never touch, not even at a corner. Tap once for a dot, twice for a star.'],
      stars: 'Stars',
      marks: ['empty', 'dot', 'star'],
      room: 'room',
      clash: 'clashes with another star',
    },
    vi: {
      title: 'Mỗi Phòng Một Sao',
      how: ['Mỗi hàng, mỗi cột, mỗi phòng có đúng một ngôi sao.', 'Các sao không chạm nhau, kể cả ở góc. Chạm một lần để chấm, hai lần để đặt sao.'],
      stars: 'Sao',
      marks: ['trống', 'chấm', 'sao'],
      room: 'phòng',
      clash: 'trùng với sao khác',
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    const p0 = make(ctx.level)
    const { n, room } = p0
    const s = { ...p0, marks: Array<number>(n * n).fill(EMPTY) }
    const history: number[][] = []
    const cell = 336 / n
    const grid = new Grid(n, n, 12, 76, cell)
    let bad = new Set<number>()
    let sweep = -1
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [t.stars, `${s.marks.filter((m) => m === STAR).length}/${n}`])
    hud()
    const set = (i: number, mark: number) => {
      s.marks[i] = mark
      bad = clashes(s, s.marks)
      hud()
      if (mark === STAR) {
        if (bad.has(i)) sfx.bad()
        else {
          sfx.good(s.marks.filter((m) => m === STAR).length)
          fx.burst(grid.cx(i), grid.cy(i), '#ffd75e', 8, 90)
        }
      } else sfx.tap()
      if (done(s, s.marks)) ctx.end({ won: true, next: true, title: word(lang, 'solved'), delay: 1000 })
    }
    const cycle = (i: number) => {
      if (i < 0) return
      history.push([...s.marks])
      set(i, (s.marks[i]! + 1) % 3)
      ctx.say(`${t.marks[s.marks[i]!]}${bad.has(i) ? `, ${t.clash}` : ''}`)
    }
    const buttons = new Buttons()
      .add(word(lang, 'undo'), 60, 500, 112, () => {
        s.marks = history.pop()!
        bad = clashes(s, s.marks)
        hud()
        sfx.tap()
      }, { key: 'back', off: () => !history.length })
      .add(word(lang, 'hint'), 188, 500, 112, () => {
        // First take away a star that is wrong, then place one that is missing.
        history.push([...s.marks])
        const right = (i: number) => s.answer[Math.floor(i / n)] === i % n
        const wrong = s.marks.findIndex((m, i) => (m === STAR && !right(i)) || (m === DOT && right(i)))
        if (wrong >= 0) return set(wrong, EMPTY)
        const y = s.answer.findIndex((x, row) => s.marks[row * n + x] !== STAR)
        set(y * n + s.answer[y]!, STAR)
      }, { key: 'h' })
    return {
      state: s,
      down(x, y) {
        grid.cursor.hide()
        sweep = grid.at(x, y)
      },
      move(x, y) {
        const i = grid.at(x, y)
        // Sliding across empty squares dots them all.
        if (sweep < 0 || i < 0 || i === sweep) return
        for (const c of [sweep, i]) if (s.marks[c] === EMPTY) {
          history.push([...s.marks])
          set(c, DOT)
        }
        sweep = i
      },
      up: () => void (sweep = -1),
      tap(x, y) {
        if (!buttons.tap(x, y)) cycle(grid.at(x, y))
      },
      key(key) {
        if (grid.cursor.key(key)) return ctx.say(`${t.room} ${room[grid.here]! + 1}, ${t.marks[s.marks[grid.here]!]}`), true
        if (key === 'ok') return cycle(grid.here), true
        return buttons.key(key)
      },
      draw(p) {
        p.still('rooms', (q) => {
          q.sky('#453a66', '#2b2440')
          q.rect(4, 74, 352, 352, '#171226', 14)
          q.rect(4, 68, 352, 352, '#1f1a30', 14)
          room.forEach((r, i) => q.rect(grid.left(i), grid.top(i), cell + 0.5, cell + 0.5, ROOMS[r]!))
          for (let i = 0; i < n * n; i++) q.frame(grid.left(i), grid.top(i), cell, cell, 'rgb(31 26 48 / 0.16)', 1)
          room.forEach((r, i) => {
            const [x, y] = [grid.left(i), grid.top(i)]
            if (i % n < n - 1 && room[i + 1] !== r) q.line([x + cell, y, x + cell, y + cell], '#1f1a30', 3.5)
            if (i + n < n * n && room[i + n] !== r) q.line([x, y + cell, x + cell, y + cell], '#1f1a30', 3.5)
          })
        })
        s.marks.forEach((m, i) => {
          const [x, y] = [grid.cx(i), grid.cy(i)]
          if (m === DOT) p.circle(x, y, cell * 0.09, 'rgb(31 26 48 / 0.6)')
          if (m === STAR) {
            p.star(x, y + 2, cell * 0.36, '#1f1a30', 5, 0.5)
            p.star(x, y, cell * 0.33, bad.has(i) ? '#ff6b5e' : '#fff3c0', 5, 0.5)
            if (bad.has(i)) p.line([x - cell * 0.3, y + cell * 0.3, x + cell * 0.3, y - cell * 0.3], '#b3261e', 3)
          }
        })
        grid.draw(p, 6)
        buttons.draw(p)
        p.lines(t.how[0]!, W / 2, 40, 320, 14, '#cfc6e6', { weight: 500 })
      },
    }
  },
})
