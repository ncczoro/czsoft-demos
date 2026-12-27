import { Buttons, define, H, Rng, W, type Pen } from '../../engine/index.ts'
import { HOLES } from './holes.ts'
import { BALL, CUP, hole, holed, millAngle, next, powerFor, shoot, start, step } from './rules.ts'

/** Pulling this far is a full stroke. */
const PULL = 150
const FOOT = 556

export default define({
  id: 'mini-golf',
  bg: '#2d6b3f',
  lowest: true,
  text: {
    en: {
      title: 'Mini Golf',
      how: ['Pull back anywhere and let go, like a slingshot.', 'Or tap the spot where the ball should stop, then Hit.', 'Nine holes. Fewer strokes are better.'],
      hole: 'Hole',
      par: 'Par',
      strokes: 'Strokes',
      total: 'Total',
      hit: 'Hit',
      ace: 'Hole in one!',
      under: 'Under par!',
      even: 'On par',
      over: '{n} over par',
      up: 'Eight strokes: next hole',
      splash: 'Splash! One stroke more',
      done: 'Round finished',
      against: 'Par {par}, you {n}',
    },
    vi: {
      title: 'Golf Tí Hon',
      how: ['Kéo lùi ở bất cứ đâu rồi thả tay, như bắn ná.', 'Hoặc chạm vào nơi bóng nên dừng rồi bấm Đánh.', 'Chín hố. Càng ít gậy càng tốt.'],
      hole: 'Hố',
      par: 'Chuẩn',
      strokes: 'Số gậy',
      total: 'Tổng',
      hit: 'Đánh',
      ace: 'Một gậy vào luôn!',
      under: 'Dưới chuẩn!',
      even: 'Đúng chuẩn',
      over: 'Hơn chuẩn {n} gậy',
      up: 'Đủ tám gậy: sang hố sau',
      splash: 'Rơi xuống nước! Thêm một gậy',
      done: 'Xong chín hố',
      against: 'Chuẩn {par}, bạn {n}',
    },
  },
  make(ctx) {
    const { fx, sfx, t } = ctx
    const s = start()
    let aim: { angle: number; power: number } | null = null
    let from: { x: number; y: number } | null = null
    let pulling = false
    let banner = ''
    let sunk = 0
    const total = () => s.strokes.reduce((a, b) => a + b, 0)
    const hud = () => ctx.hud([t.hole, `${s.hole + 1}/${HOLES.length}`], [t.par, hole(s).par], [t.strokes, s.strokes[s.hole]!], [t.total, total()])
    hud()
    const ready = () => !s.rolling && !holed(s) && !banner
    const go = () => {
      if (!aim || !ready()) return sfx.bad()
      sfx.tone(340, 50, { type: 'square', vol: 0.2, slide: 200 })
      sfx.noise(40, 0.3 + aim.power * 0.4, 1800)
      shoot(s, aim.angle, aim.power)
      aim = null
      hud()
    }
    const finish = () => {
      const n = s.strokes[s.hole]!
      const over = n - hole(s).par
      banner = !s.in ? t.up : n === 1 ? t.ace : over < 0 ? t.under : over ? t.over.replace('{n}', String(over)) : t.even
      ctx.say(banner)
      if (s.in) {
        const [x, y] = hole(s).cup
        fx.burst(x, y, '#ffe08a', n === 1 ? 50 : 24, 200)
        if (over <= 0) sfx.win()
        else sfx.good(4)
        fx.tween(240, (k) => (sunk = k))
      } else sfx.bad()
      ctx.wake(1700)
      ctx.after(1500, () => {
        banner = ''
        sunk = 0
        if (next(s)) {
          hud()
          ctx.say(`${t.hole} ${s.hole + 1}, ${t.par} ${hole(s).par}`)
          return
        }
        const par = HOLES.reduce((a, h) => a + h.par, 0)
        ctx.end({ title: t.done, won: total() <= par ? true : undefined, score: total(), lines: [t.against.replace('{par}', String(par)).replace('{n}', String(total()))] })
      })
    }
    const buttons = new Buttons().add(t.hit, W / 2 - 70, 586, 140, go, { key: 'h', on: () => ready() && !!aim, off: () => !ready() || !aim })

    const inShape = (p: Pen, shape: readonly number[], draw: () => void) => {
      const { c } = p
      c.save()
      c.beginPath()
      for (let i = 0; i < shape.length; i += 2) c.lineTo(shape[i]!, shape[i + 1]!)
      c.closePath()
      c.clip()
      draw()
      c.restore()
    }
    const course = (q: Pen) => {
      const at = hole(s)
      q.sky('#3c8350', '#2d6b3f')
      const r = new Rng(s.hole + 3)
      for (let i = 0; i < 70; i++) {
        const x = r.range(0, W)
        const y = r.range(0, H)
        q.line([x - 3, y - 6, x, y, x + 3, y - 6], '#25593a', 2)
        if (i % 5 === 0) for (let k = 0; k < 5; k++) q.circle(x + 9 + Math.cos(k * 1.26) * 3.4, y + Math.sin(k * 1.26) * 3.4, 2.2, ['#ffd8e4', '#fff3b0', '#cfe0ff'][i % 3]!)
      }
      q.at(0, 5, () => q.line(at.edge, '#1d4a2c', 18, true))
      q.line(at.edge, '#8a5a34', 17, true)
      q.line(at.edge, '#b57a48', 12, true)
      q.poly(at.edge, '#7ed07a')
      inShape(q, at.edge, () => {
        for (let i = 0; i < 16; i += 2) q.rect(0, i * 38, W, 38, '#74c671')
        for (const [x, y, w, h, , ay] of at.slopes ?? []) {
          q.rect(x, y, w, h, '#5fb364')
          for (let c = 0; c < 5; c++) for (let l = 0; l < 3; l++) {
            const ax = x + (c + 0.5) * (w / 5)
            const top = y + (l + 0.5) * (h / 3)
            const d = ay > 0 ? 8 : -8
            q.line([ax - 9, top - d / 2, ax, top + d / 2, ax + 9, top - d / 2], '#dff5cf', 3.4)
          }
        }
        for (const [x, y, w, h] of at.sand ?? []) {
          q.rect(x, y, w, h, '#ecd59a', 26)
          for (let i = 0; i < 50; i++) q.circle(r.range(x + 8, x + w - 8), r.range(y + 8, y + h - 8), 1.2, '#cfb06c')
        }
        for (const [x, y, w, h] of at.water ?? []) {
          q.oval(x + w / 2, y + h / 2, w / 2 + 4, h / 2 + 4, '#d9c48c')
          q.oval(x + w / 2, y + h / 2, w / 2, h / 2, '#3f9ad6')
          for (const [dx, dy, l] of [[-0.35, -0.3, 0.4], [0, 0.1, 0.5], [-0.3, 0.45, 0.35]] as const) q.line([x + w / 2 + dx * w * 0.8, y + h / 2 + dy * h * 0.8, x + w / 2 + (dx * 0.8 + l) * w, y + h / 2 + dy * h * 0.8], '#8fd0f5', 3)
        }
      })
      const [tx, ty] = at.tee
      q.rect(tx - 17, ty - 12, 34, 24, '#4c9a57', 5)
      const [cx, cy] = at.cup
      q.circle(cx, cy, CUP + 2.5, '#ffffff')
      q.circle(cx, cy, CUP + 0.5, '#16301f')
      for (const b of at.blocks ?? []) {
        q.at(0, 5, () => q.poly(b, 'rgb(20 50 30 / 0.35)'))
        q.poly(b, '#8a5a34')
        inShape(q, b, () => {
          for (let y = 0; y < H; y += 12) q.line([0, y, W, y], '#a56d40', 5)
        })
        q.line(b, '#6f4526', 2.5, true)
      }
      for (const [x, y, br] of at.bumpers ?? []) {
        q.circle(x, y + 5, br, 'rgb(20 50 30 / 0.35)')
        q.circle(x, y, br, '#d8443c')
        q.ring(x, y, br - 4, '#ffffff', 4)
        q.circle(x, y, br * 0.42, '#ffffff')
      }
    }
    return {
      state: s,
      get live() {
        return s.rolling || (!!hole(s).mills && !banner)
      },
      down(x, y) {
        if (ready() && y < FOOT) from = { x, y }
      },
      move(x, y) {
        if (!from || !ready()) return
        const dx = from.x - x
        const dy = from.y - y
        const far = Math.hypot(dx, dy)
        if (far > 14) pulling = true
        if (pulling) aim = { angle: Math.atan2(dy, dx), power: Math.min(1, far / PULL) }
      },
      up(_x, _y, _finger, cancelled) {
        if (pulling && !cancelled && aim && aim.power > 0.08) go()
        else if (pulling) aim = null
        from = null
        pulling = false
      },
      tap(x, y) {
        if (buttons.tap(x, y) || !ready() || y > FOOT) return
        aim = { angle: Math.atan2(y - s.y, x - s.x), power: powerFor(Math.hypot(x - s.x, y - s.y)) }
        sfx.tap()
      },
      key(key) {
        if (!ready()) return key === 'ok'
        if (!aim && ['left', 'right', 'up', 'down', 'ok'].includes(key)) {
          const [x, y] = hole(s).cup
          aim = { angle: Math.atan2(y - s.y, x - s.x), power: 0.5 }
        } else if (key === 'left' || key === 'right') aim!.angle += key === 'left' ? -0.05 : 0.05
        else if (key === 'up' || key === 'down') aim!.power = Math.max(0.05, Math.min(1, aim!.power + (key === 'up' ? 0.04 : -0.04)))
        else if (key === 'ok') go()
        else return buttons.key(key)
        return true
      },
      update(dt) {
        const { x, y } = s
        for (const e of step(s, dt)) {
          if (e.kind === 'splash') {
            sfx.noise(420, 0.5, 500)
            for (let i = 0; i < 2; i++) fx.burst(x, y, '#d7f1ff', 16, 150)
            fx.note(t.splash, W / 2, y - 30, '#ffffff', 18)
            ctx.say(t.splash)
            hud()
          } else if (e.kind === 'cup') sfx.tone(500, 140, { type: 'sine', slide: 180, vol: 0.5 })
          else if (e.kind === 'bump') {
            sfx.tone(620, 90, { type: 'square', vol: 0.18, slide: 900 })
            fx.burst(s.x, s.y, '#ffffff', 6, 90)
          } else if ('power' in e) sfx.tone(e.kind === 'mill' ? 260 : 200, 40, { type: 'sine', vol: Math.min(0.5, e.power / 500) })
          if (holed(s)) finish()
        }
      },
      draw(p) {
        p.still(`hole${s.hole}`, course)
        const at = hole(s)
        for (const m of at.mills ?? []) {
          const a = millAngle(m, s.time)
          const x = Math.cos(a) * m[2]
          const y = Math.sin(a) * m[2]
          p.line([m[0] - x, m[1] - y + 5, m[0] + x, m[1] + y + 5], 'rgb(20 50 30 / 0.3)', 9)
          p.line([m[0] - x, m[1] - y, m[0] + x, m[1] + y], '#f4ead6', 9)
          for (const d of [-1, 1]) p.line([m[0] + x * d * 0.35, m[1] + y * d * 0.35, m[0] + x * d, m[1] + y * d], '#d8443c', 9)
          p.circle(m[0], m[1], 9, '#8a5a34')
          p.circle(m[0], m[1], 4, '#f4ead6')
        }
        if (aim) {
          const c = Math.cos(aim.angle)
          const d = Math.sin(aim.angle)
          const long = 34 + aim.power * 120
          for (let i = 20; i < long; i += 13) p.circle(s.x + c * i, s.y + d * i, 3, '#ffffff')
          p.poly([s.x + c * (long + 13), s.y + d * (long + 13), s.x + c * long - d * 8, s.y + d * long + c * 8, s.x + c * long + d * 8, s.y + d * long - c * 8], '#ffffff')
          // The stick, drawn back as far as the stroke is strong.
          const back = 12 + aim.power * 46
          p.line([s.x - c * back, s.y - d * back, s.x - c * (back + 60), s.y - d * (back + 60)], '#7a4a2a', 5)
          p.line([s.x - c * back - d * 8, s.y - d * back + c * 8, s.x - c * back + d * 8, s.y - d * back - c * 8], '#dfe5ec', 7)
        }
        const small = s.in ? 1 - sunk : 1
        if (small > 0) {
          p.oval(s.x + 2, s.y + 4, BALL * small, BALL * 0.7 * small, 'rgb(15 40 20 / 0.35)')
          p.circle(s.x, s.y, BALL * small, '#ffffff')
          p.circle(s.x - 2, s.y - 2, 2 * small, '#dfe8ee')
        }
        const [fx_, fy] = at.cup
        p.line([fx_ + 9, fy - 3, fx_ + 9, fy - 46], '#f4ead6', 3)
        p.poly([fx_ + 9, fy - 47, fx_ + 34, fy - 38, fx_ + 9, fy - 29], '#ffcf3d')
        p.rect(0, FOOT, W, H - FOOT, 'rgb(14 38 24 / 0.9)')
        p.rect(20, 566, W - 40, 10, 'rgb(255 255 255 / 0.16)', 5)
        if (aim) p.rect(20, 566, (W - 40) * aim.power, 10, aim.power > 0.8 ? '#ff8a5c' : '#ffe07a', 5)
        buttons.draw(p)
        if (banner) {
          p.rect(30, 268, W - 60, 64, 'rgb(14 38 24 / 0.92)', 18)
          p.text(banner, W / 2, 300, 24, '#ffffff', { max: W - 90 })
        }
        p.text(`${s.hole + 1}`, 24, 32, 26, 'rgb(255 255 255 / 0.85)', { weight: 800 })
      },
    }
  },
})
