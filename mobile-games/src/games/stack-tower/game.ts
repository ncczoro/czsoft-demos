import { approach, define, H, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { drop, FLOOR_H, start, step, type Floor } from './rules.ts'

const BASE = 560

export default define({
  id: 'stack-tower',
  bg: '#28406b',
  text: {
    en: {
      title: 'Stack Tower',
      how: ['Tap to drop each floor on the one below.', 'What hangs over falls off. Three perfect drops in a row build it back.'],
      floors: 'Floors',
      perfect: 'Perfect!',
      grew: 'Wider!',
      row: 'In a row',
    },
    vi: {
      title: 'Xây Tháp Cao',
      how: ['Chạm để thả tầng mới lên tầng dưới.', 'Phần thừa sẽ rơi mất. Ba lần chuẩn liên tiếp thì tầng rộng trở lại.'],
      floors: 'Tầng',
      perfect: 'Chuẩn!',
      grew: 'Rộng hơn!',
      row: 'Liên tiếp',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start()
    let cam = 0
    /** How far the newest floor still has to fall, and the pieces that were cut off. */
    let fall = 0
    let scraps: (Floor & { y: number; vy: number; turn: number; spin: number; hue: number })[] = []
    const hud = () => ctx.hud([t.floors, s.score], [t.row, s.streak], [word(lang, 'best'), Math.max(ctx.best, s.score)])
    hud()
    const top = (i: number) => BASE - (i + 1) * FLOOR_H
    const hueOf = (i: number) => (i * 2 + Math.floor(i / 4)) % 8

    const act = () => {
      if (s.over) return
      const [x, w] = [s.x, s.w]
      const d = drop(s, rng)
      hud()
      if (!d) {
        scraps.push({ x, w, y: top(s.score + 1) - 46, vy: 0, turn: 0, spin: s.dir * 1.2, hue: hueOf(s.score + 1) })
        sfx.bad()
        fx.shake(6)
        return ctx.end({ score: s.score, lines: [`${t.floors} ${s.score}`], delay: 1300 })
      }
      const floor = s.floors.at(-1)!
      const y = top(s.score) + cam
      fall = 46
      if (d.cut) {
        scraps.push({ ...d.cut, y: top(s.score), vy: 0, turn: 0, spin: d.cut.x > floor.x ? 2 : -2, hue: hueOf(s.score) })
        sfx.drop()
      } else {
        sfx.good(s.streak + 1)
        fx.note(d.grew ? t.grew : t.perfect, floor.x + floor.w / 2, y - 20, '#fff3b0', 22)
        fx.burst(floor.x, y + 16, '#fff3b0', 8)
        fx.burst(floor.x + floor.w, y + 16, '#fff3b0', 8)
      }
      if (s.score % 5 === 0 || d.grew) ctx.say(`${t.floors} ${s.score}`)
    }

    const floor = (p: Pen, x: number, y: number, w: number, i: number) => {
      const h = HUES[hueOf(i)]!
      p.rect(x, y, w, FLOOR_H, h.face)
      p.rect(x, y, w, 5, h.light)
      p.rect(x, y + FLOOR_H - 5, w, 5, h.edge)
      const n = Math.max(1, Math.floor((w - 8) / 24))
      const gap = w / n
      const lit = new Rng(i * 7 + 1)
      if (w > 14) for (let k = 0; k < n; k++) p.rect(x + gap * (k + 0.5) - 6, y + 10, Math.min(12, w - 6), 14, lit.chance(0.6) ? '#fff1b5' : '#2b3a57', 2)
    }
    return {
      state: s,
      live: true,
      down: act,
      key: (key) => (key === 'ok' || key === 'down' ? (act(), true) : false),
      update(dt) {
        step(s, dt)
        fall = Math.max(0, fall - 420 * dt)
        cam = approach(cam, Math.max(0, (s.score - 5) * FLOOR_H), 6, dt)
        for (const c of scraps) {
          c.vy += 900 * dt
          c.y += c.vy * dt
          c.turn += c.spin * dt
        }
        scraps = scraps.filter((c) => c.y + cam < H + 200)
      },
      draw(p) {
        // The sky goes from afternoon to night as the tower grows.
        const up = Math.min(1, cam / 1400)
        p.still('day', (q) => q.sky('#7fc0ea', '#bfe3f2', '#fdeccb'))
        p.fade(up * 1.6, () => p.still('dusk', (q) => q.sky('#28406b', '#8a5f93', '#f0956c')))
        p.fade(up * 2 - 1, () =>
          p.still('night', (q) => {
            q.sky('#0a1026', '#16204a', '#2b2f66')
            const r = new Rng(5)
            for (let i = 0; i < 90; i++) q.fade(r.range(0.3, 1), () => q.circle(r.range(0, W), r.range(0, H), r.range(0.5, 1.6), '#ffffff'))
          }),
        )
        const city = new Rng(2)
        for (let x = -10; x < W; ) {
          const w = city.range(28, 60)
          const h = city.range(50, 170)
          p.fade(0.4, () => p.rect(x, BASE - h + cam * 0.55, w, h + 400, '#41587f'))
          x += w + 4
        }
        for (let i = 0; i < 5; i++) {
          const y = ((i * 260 - 300 + cam * 0.8) % 1300) - 120
          p.fade(0.5, () => {
            p.oval(60 + i * 67, y, 46, 13, '#ffffff')
            p.oval(82 + i * 67, y - 9, 26, 14, '#ffffff')
          })
        }
        p.rect(0, BASE + cam, W, H, '#5d8a52')
        p.rect(0, BASE + cam, W, 8, '#7fae6c')
        s.floors.forEach((f, i) => {
          const y = top(i) + cam - (i === s.floors.length - 1 ? fall : 0)
          if (y < H) floor(p, f.x, y, f.w, i)
        })
        for (const c of scraps) p.at(c.x + c.w / 2, c.y + cam + FLOOR_H / 2, () => floor(p, -c.w / 2, -FLOOR_H / 2, c.w, s.score), c.turn)
        if (!s.over) {
          const y = top(s.score + 1) + cam - 46
          const mid = s.x + s.w / 2
          p.rect(mid - 1, -10, 2, y, '#2b3348')
          p.line([s.x + 6, y, mid, y - 22, s.x + s.w - 6, y], '#2b3348', 2)
          floor(p, s.x, y, s.w, s.score + 1)
        }
        p.text(s.score, W / 2, 54, 46, '#ffffff', { weight: 800 })
      },
    }
  },
})
