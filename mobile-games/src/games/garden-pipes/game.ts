import { define, easeOut, Grid, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { done, make, SIDES, turn, wet } from './rules.ts'

const DIRS = [[0, -1], [1, 0], [0, 1], [-1, 0]] as const

export default define({
  id: 'garden-pipes',
  bg: '#1f3322',
  levels: true,
  text: {
    en: {
      title: 'Garden Pipes',
      how: ['Tap a pipe to turn it.', 'Join them all to the tap, and every flower opens.'],
      turns: 'Turns',
      par: 'Par',
      open: 'opens',
      sides: ['up', 'right', 'down', 'left'],
      wet: 'watered',
      dry: 'dry',
    },
    vi: {
      title: 'Nối Ống Tưới Vườn',
      how: ['Chạm vào ống để xoay.', 'Nối tất cả với vòi nước, mọi bông hoa sẽ nở.'],
      turns: 'Lượt xoay',
      par: 'Chuẩn',
      open: 'mở',
      sides: ['lên', 'phải', 'xuống', 'trái'],
      wet: 'có nước',
      dry: 'khô',
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    const s = make(ctx.level)
    const cell = Math.min(336 / s.cols, 540 / s.rows)
    const grid = new Grid(s.cols, s.rows, (W - s.cols * cell) / 2, 50 + (540 - s.rows * cell) / 2, cell)
    let water = wet(s)
    /** Pipes still turning, as the part of the turn left. */
    const turning = new Map<number, number>()
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [t.turns, s.turns], [t.par, s.par])
    hud()
    const describe = (i: number) => `${t.open} ${SIDES.flatMap((bit, n) => (s.pipes[i]! & bit ? [t.sides[n]] : [])).join(', ')}, ${water.has(i) ? t.wet : t.dry}`

    const rotate = (i: number) => {
      if (i < 0) return
      s.pipes[i] = turn(s.pipes[i]!)
      s.turns++
      hud()
      const before = water.size
      water = wet(s)
      if (water.size > before) sfx.good(Math.min(10, water.size - before))
      else sfx.tap()
      fx.tween(130, (k) => turning.set(i, 1 - easeOut(k)), () => turning.delete(i))
      ctx.say(describe(i))
      if (done(s)) {
        s.pipes.forEach((_, c) => ctx.after(c * 14, () => fx.burst(grid.cx(c), grid.cy(c), HUES[c % 8]!.light, 3, 80)))
        ctx.end({ won: true, next: true, title: word(lang, 'solved'), lines: [`${t.turns} ${s.turns} · ${t.par} ${s.par}`], delay: 1300 })
      }
    }

    const pipe = (p: Pen, i: number) => {
      const bits = s.pipes[i]!
      const on = water.has(i)
      const sides = SIDES.flatMap((bit, n) => (bits & bit ? [DIRS[n]!] : []))
      const wide = cell * 0.3
      p.at(grid.cx(i), grid.cy(i), () => {
        for (const [color, w, dy] of [['#1b2a20', wide + 7, 3], [on ? '#8fb7c9' : '#9aa39a', wide + 5, 0], [on ? '#36a6e8' : '#5d665e', wide * 0.55, 0]] as const) {
          for (const [dx, dy2] of sides) p.line([0, dy, dx * cell * 0.47, dy2 * cell * 0.47 + dy], color, w)
        }
        if (sides.length === 1) {
          // An end: a flower that opens when water arrives.
          const hue = HUES[[0, 1, 4, 5][i % 4]!]!
          p.circle(0, 0, cell * 0.27, '#2d5a35')
          if (on) {
            for (let n = 0; n < 6; n++) p.circle(Math.cos(n * 1.047) * cell * 0.17, Math.sin(n * 1.047) * cell * 0.17, cell * 0.11, hue.face)
            p.circle(0, 0, cell * 0.1, '#ffe28a')
          } else {
            p.oval(0, 0, cell * 0.1, cell * 0.17, hue.edge)
            p.oval(0, cell * 0.06, cell * 0.12, cell * 0.12, '#4d8a55')
          }
        } else p.circle(0, 0, wide * 0.42, on ? '#7cc9f5' : '#7c857d')
        if (i === s.tap) {
          p.circle(0, 0, cell * 0.24, '#b8741a')
          p.circle(0, 0, cell * 0.2, '#f2b13d')
          p.rect(-cell * 0.15, -cell * 0.035, cell * 0.3, cell * 0.07, '#7a4a0c', 2)
          p.rect(-cell * 0.035, -cell * 0.15, cell * 0.07, cell * 0.3, '#7a4a0c', 2)
        }
      }, -(turning.get(i) ?? 0) * (Math.PI / 2))
    }

    return {
      state: s,
      tap(x, y) {
        grid.cursor.hide()
        rotate(grid.at(x, y))
      },
      key(key) {
        if (grid.cursor.key(key)) return ctx.say(describe(grid.here)), true
        if (key === 'ok') return rotate(grid.here), true
        return false
      },
      draw(p) {
        p.still('garden', (q) => {
          q.sky('#4f8a4c', '#2f5c36', '#1f3322')
          const r = new Rng(8)
          for (let i = 0; i < 70; i++) {
            const x = r.range(0, W)
            const y = r.range(0, 640)
            q.line([x, y, x - 3, y - 8], 'rgb(255 255 255 / 0.12)', 1.5)
            q.line([x, y, x + 3, y - 7], 'rgb(255 255 255 / 0.12)', 1.5)
          }
          q.rect(grid.x - 8, grid.y - 4, s.cols * cell + 16, s.rows * cell + 14, '#1c120a', 16)
          q.rect(grid.x - 8, grid.y - 8, s.cols * cell + 16, s.rows * cell + 16, '#8a5f3a', 16)
          for (let i = 0; i < s.cols * s.rows; i++) q.rect(grid.left(i) + 1, grid.top(i) + 1, cell - 2, cell - 2, (i + Math.floor(i / s.cols)) % 2 ? '#5b3d25' : '#634329', 5)
        })
        for (let i = 0; i < s.pipes.length; i++) pipe(p, i)
        grid.draw(p)
      },
    }
  },
})
