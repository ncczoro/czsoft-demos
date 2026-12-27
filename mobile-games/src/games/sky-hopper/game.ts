import { define, H, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { GROUND, KITE_R, KITE_X, lift, POLE, speed, start, step, type Gate } from './rules.ts'

export default define({
  id: 'sky-hopper',
  bg: '#e08a5c',
  text: {
    en: {
      title: 'Sky Hopper',
      how: ['Tap to lift the kite.', 'Fly it through the bamboo without touching.'],
      ready: 'Tap to fly',
      gates: 'Gates',
    },
    vi: {
      title: 'Diều Vượt Tre',
      how: ['Chạm để nâng cánh diều.', 'Bay qua các khe tre mà không va chạm.'],
      ready: 'Chạm để bay',
      gates: 'Cổng',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(rng)
    let far = 0
    let tilt = 0
    const trail: number[] = []
    const hud = () => ctx.hud([t.gates, s.score], [word(lang, 'best'), Math.max(ctx.best, s.score)])
    hud()
    const flap = () => {
      if (s.over) return
      lift(s)
      sfx.tone(480, 70, { type: 'sine', vol: 0.35, slide: 700 })
    }
    const pole = (p: Pen, x: number, from: number, to: number, down: boolean) => {
      for (const [dx, w] of [[-POLE / 2 + 1, 24], [3, 23]] as const) {
        p.rect(x + dx, from, w, to - from, '#6f9a3c')
        p.rect(x + dx, from, 7, to - from, '#9cc45e')
        p.rect(x + dx + w - 5, from, 5, to - from, '#4c7226')
        for (let y = down ? to - 12 : from + 12; y > from && y < to; y += (down ? -1 : 1) * 46) p.rect(x + dx - 1, y - 2, w + 2, 5, '#4c7226', 2)
      }
      const end = down ? to : from
      p.rect(x - POLE / 2 - 3, end - 6, POLE + 6, 12, '#4c7226', 5)
      p.rect(x - POLE / 2 - 3, end - 7, POLE + 6, 10, '#86b04a', 5)
    }
    const gate = (p: Pen, g: Gate) => {
      pole(p, g.x, -4, g.y - g.gap / 2, true)
      pole(p, g.x, g.y + g.gap / 2, GROUND, false)
    }
    return {
      state: s,
      live: true,
      down: flap,
      key: (key) => (key === 'ok' || key === 'up' ? (flap(), true) : false),
      update(dt) {
        far += (s.flying ? speed(s.score) : 60) * dt
        tilt += ((s.flying ? Math.max(-0.5, Math.min(0.9, s.vy / 480)) : 0) - tilt) * 0.2
        trail.unshift(s.flying ? s.y : 300 + Math.sin(s.time * 3) * 6)
        trail.length = Math.min(trail.length, 40)
        if (step(s, dt, rng)) {
          sfx.good(s.score % 12)
          hud()
          if (s.score % 5 === 0) ctx.say(`${t.gates} ${s.score}`)
        }
        if (s.over) {
          sfx.hit()
          fx.shake(8)
          fx.burst(KITE_X, s.y, HUES[0]!.light, 18)
          ctx.end({ score: s.score, lines: [`${t.gates} ${s.score}`] })
        }
      },
      draw(p) {
        p.still('sky', (q) => {
          q.sky('#4f6fb0', '#c58ab0', '#f5a96b', '#fbd38a')
          q.circle(262, 420, 58, '#fff0c0')
          const r = new Rng(3)
          for (let i = 0; i < 9; i++) q.fade(0.3, () => q.oval(r.range(0, W), r.range(60, 330), r.range(30, 74), r.range(5, 11), '#ffffff'))
        })
        // Hills in two layers, moving at their own speeds.
        for (const [color, base, height, rate, wide] of [['#b9798f', 520, 70, 0.12, 190], ['#7d6a8f', 560, 60, 0.28, 150]] as const) {
          const off = (far * rate) % wide
          p.shape(color, (c) => {
            c.moveTo(0, H)
            for (let x = -wide - off; x < W + wide; x += wide) {
              c.lineTo(x, base)
              c.quadraticCurveTo(x + wide / 2, base - height * 2, x + wide, base)
            }
            c.lineTo(W, H)
          })
        }
        for (const g of s.gates) gate(p, g)
        p.rect(0, GROUND, W, H - GROUND, '#5d7f3a')
        p.rect(0, GROUND, W, 7, '#8fb452')
        for (let x = -(far % 36); x < W; x += 36) p.poly([x, GROUND + 7, x + 12, GROUND + 7, x + 4, H, x - 10, H], '#547433')
        const y = s.flying ? s.y : 300 + Math.sin(s.time * 3) * 6
        // The tail follows the path the kite took.
        const tail: number[] = [KITE_X - 6, y + 10]
        for (let i = 4; i < trail.length; i += 5) tail.push(KITE_X - 8 - i * 1.9, trail[i]! + 12 + Math.sin(far * 0.06 + i) * 3)
        if (tail.length > 3) p.line(tail, '#ffffff', 2)
        for (let i = 2; i < tail.length; i += 4) p.poly([tail[i]! - 5, tail[i + 1]! - 4, tail[i]! + 5, tail[i + 1]! + 4, tail[i]! + 5, tail[i + 1]! - 4, tail[i]! - 5, tail[i + 1]! + 4], HUES[1]!.face)
        p.at(KITE_X, y, () => {
          const r = KITE_R * 1.55
          p.poly([0, -r, r * 0.86, 0, 0, r, -r * 0.86, 0], '#ffffff')
          p.poly([0, -r + 3, r * 0.86 - 3, 0, 0, 0], HUES[0]!.face)
          p.poly([0, -r + 3, -r * 0.86 + 3, 0, 0, 0], HUES[1]!.face)
          p.poly([0, r - 3, r * 0.86 - 3, 0, 0, 0], HUES[1]!.edge)
          p.poly([0, r - 3, -r * 0.86 + 3, 0, 0, 0], HUES[0]!.edge)
        }, 0.5 + tilt)
        if (!s.flying) {
          p.rect(W / 2 - 80, 384, 160, 42, 'rgb(20 24 40 / 0.6)', 21)
          p.text(t.ready, W / 2, 405, 18, '#ffffff', { weight: 600, max: 140 })
        }
        p.text(s.score, W / 2, 60, 52, 'rgb(255 255 255 / 0.9)', { weight: 800 })
      },
    }
  },
})
