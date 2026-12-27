import { Buttons, define, Grid, H, Rng, W, word } from '../../engine/index.ts'
import { make, press, solve } from './rules.ts'

export default define({
  id: 'night-lights',
  bg: '#0c1226',
  levels: true,
  text: {
    en: {
      title: 'Night Lights',
      how: ['A tap switches a window and its neighbours.', 'Put out every light so the house can sleep.'],
      par: 'Par',
      on: 'light on',
      off: 'dark',
      lit: 'windows lit',
    },
    vi: {
      title: 'Tắt Đèn Đi Ngủ',
      how: ['Chạm một cửa sổ sẽ đổi đèn của nó và các cửa sổ bên cạnh.', 'Tắt hết đèn để cả nhà đi ngủ.'],
      par: 'Chuẩn',
      on: 'sáng đèn',
      off: 'tối',
      lit: 'cửa sổ còn sáng',
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    const s = make(ctx.level)
    const n = s.cols * s.rows
    const cell = Math.min(270 / s.cols, 330 / s.rows)
    const grid = new Grid(s.cols, s.rows, (W - s.cols * cell) / 2, 196 + (330 - s.rows * cell) / 2, cell)
    const history: number[] = []
    let tip = -1
    const lit = (i: number) => ((s.lights >> i) & 1) === 1
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [word(lang, 'moves'), s.presses], [t.par, s.par])
    hud()
    const flick = (i: number) => {
      if (i < 0) return
      history.push(i)
      const before = s.lights
      press(s, i)
      tip = -1
      hud()
      if (s.lights < before) sfx.good(2)
      else sfx.tap()
      const left = Array.from({ length: n }, (_, c) => lit(c)).filter(Boolean).length
      ctx.say(`${left} ${t.lit}`)
      if (!s.lights) {
        for (let i = 0; i < 12; i++) ctx.after(i * 70, () => fx.burst(40 + i * 26, 90 + (i % 3) * 26, '#fff2b8', 5, 60))
        ctx.end({ won: true, next: true, title: word(lang, 'solved'), lines: [`${word(lang, 'moves')} ${s.presses} · ${t.par} ${s.par}`], delay: 1300 })
      }
    }
    const buttons = new Buttons()
      .add(word(lang, 'undo'), 60, 578, 112, () => {
        press(s, history.pop()!)
        s.presses -= 2
        hud()
        sfx.tap()
      }, { key: 'back', off: () => !history.length })
      .add(word(lang, 'hint'), 188, 578, 112, () => {
        const answer = solve(s.cols, s.rows, s.lights)!
        tip = Array.from({ length: n }, (_, i) => i).find((i) => (answer >> i) & 1) ?? -1
        sfx.pick()
      }, { key: 'h' })
    return {
      state: s,
      tap(x, y) {
        grid.cursor.hide()
        if (!buttons.tap(x, y)) flick(grid.at(x, y))
      },
      key(key) {
        if (grid.cursor.key(key)) return ctx.say(lit(grid.here) ? t.on : t.off), true
        if (key === 'ok') return flick(grid.here), true
        return buttons.key(key)
      },
      draw(p) {
        p.still('night', (q) => {
          q.sky('#131b3d', '#26305c', '#4a4a78')
          const r = new Rng(ctx.level)
          for (let i = 0; i < 60; i++) q.fade(r.range(0.3, 0.9), () => q.circle(r.range(0, W), r.range(0, 250), r.range(0.5, 1.6), '#ffffff'))
          q.shape('#f6eccb', (c) => {
            c.arc(296, 74, 26, -2, 1.7)
            c.arc(285, 70, 24, 1.35, -1.6, true)
          })
          for (const [x, h] of [[-14, 230], [40, 170], [300, 260], [250, 150]]) q.rect(x!, H - h!, 84, h!, '#182042')
          const wide = s.cols * cell + 34
          const top = grid.y - 26
          const left = (W - wide) / 2
          q.poly([left - 12, top, W / 2, top - 74, left + wide + 12, top], '#5e2f3a')
          q.poly([left - 12, top, W / 2, top - 74, W / 2, top], '#6f3945')
          q.rect(W / 2 + wide * 0.22, top - 70, 22, 44, '#4a2730')
          q.rect(left, top, wide, H - top, '#7d5a4c')
          q.rect(left, top, 9, H - top, '#8f6a5a')
          for (let y = top + 14; y < H; y += 14) q.rect(left, y, wide, 1.5, 'rgb(0 0 0 / 0.12)')
          q.rect(0, H - 34, W, 34, '#14211c')
        })
        for (let i = 0; i < n; i++) {
          const x = grid.left(i) + 5
          const y = grid.top(i) + 5
          const w = cell - 10
          const on = lit(i)
          if (on) p.fade(0.28, () => p.rect(x - 5, y - 5, w + 10, w + 10, '#ffd36b', 10))
          p.rect(x, y, w, w, '#f0e6d6', 6)
          p.rect(x + 4, y + 4, w - 8, w - 8, on ? '#ffd257' : '#1b2446', 3)
          if (on) {
            // Someone still awake: a lampshade in the lit window.
            p.circle(x + w / 2, y + w * 0.58, w * 0.2, '#fff3c4')
            p.poly([x + w * 0.34, y + w * 0.5, x + w * 0.66, y + w * 0.5, x + w * 0.58, y + w * 0.3, x + w * 0.42, y + w * 0.3], '#d1762f')
          } else {
            p.rect(x + 4, y + 4, w * 0.18, w - 8, '#3a4678', 2)
            p.rect(x + w - 4 - w * 0.18, y + 4, w * 0.18, w - 8, '#3a4678', 2)
          }
          p.rect(x + w / 2 - 1.5, y + 4, 3, w - 8, '#f0e6d6')
          p.rect(x + 4, y + w / 2 - 1.5, w - 8, 3, '#f0e6d6')
          if (tip === i) p.frame(x - 4, y - 4, w + 8, w + 8, '#ffffff', 4, 10)
        }
        grid.draw(p)
        buttons.draw(p)
      },
    }
  },
})
