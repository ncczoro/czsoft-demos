import { clamp, define, H, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { score, start, step, type Cloud } from './rules.ts'

/** Where the highest point so far sits on the screen. */
const EYE = 270
/** Day turns to evening, then to night, on the way up. */
const SKIES: [number, [number, number, number]][] = [
  [0, [126, 196, 236]],
  [3000, [112, 158, 224]],
  [6500, [214, 138, 158]],
  [10000, [86, 66, 134]],
  [14000, [22, 26, 66]],
]

function sky(up: number): string {
  const i = Math.max(0, SKIES.findLastIndex(([at]) => at <= up))
  const [a, from] = SKIES[i]!
  const [b, to] = SKIES[i + 1] ?? [a + 1, from]
  const k = clamp((up - a) / (b - a), 0, 1)
  return `rgb(${from.map((v, n) => Math.round(v + (to[n]! - v) * k)).join(' ')})`
}

export default define({
  id: 'cloud-climber',
  bg: '#7ec4ec',
  text: {
    en: {
      title: 'Cloud Climber',
      how: ['The frog jumps by itself. Drag left and right to steer.', 'Out on one side, in on the other. Grey clouds hold only once.'],
      height: 'Height',
      stars: 'Stars',
    },
    vi: {
      title: 'Nhảy Lên Mây',
      how: ['Chú ếch tự nhảy. Kéo tay sang trái, phải để lái.', 'Ra mép này sẽ vào mép kia. Mây xám chỉ đỡ được một lần.'],
      height: 'Độ cao',
      stars: 'Sao',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, t, lang } = ctx
    const s = start(rng)
    let key = 0
    let drag: { from: number; push: number } | null = null
    let cam = 0
    let squash = 0
    let face = 1
    let shown = ''
    let told = 0
    const hud = () => {
      const now = `${Math.floor(s.top / 10)}|${s.stars}`
      if (now === shown) return
      shown = now
      ctx.hud([t.height, `${Math.floor(s.top / 10)} m`], [t.stars, s.stars], [word(lang, 'best'), Math.max(ctx.best, score(s))])
    }
    hud()
    const Y = (y: number) => H - 90 - (y - cam)
    const cloud = (p: Pen, c: Cloud) => {
      const y = Y(c.y)
      if (y < -30 || y > H + 30 || c.gone) return
      if (c.w > 200) {
        p.rect(0, y, W, H, '#6fbf62')
        p.rect(0, y, W, 9, '#8ed47c')
        return
      }
      const [top, low] = c.kind === 'thin' ? ['#b9c1cf', '#98a2b5'] : c.kind === 'drift' ? ['#fff0c9', '#eccf8d'] : ['#ffffff', '#cfe0f2']
      const half = c.w / 2
      p.rect(c.x - half, y, c.w, 15, low, 7.5)
      p.circle(c.x - half * 0.45, y + 4, half * 0.36, low)
      p.circle(c.x + half * 0.3, y + 3, half * 0.42, low)
      p.rect(c.x - half, y, c.w, 11, top, 5.5)
      p.circle(c.x - half * 0.45, y + 3, half * 0.3, top)
      p.circle(c.x + half * 0.3, y + 2, half * 0.36, top)
      if (c.kind === 'thin') for (const d of [-0.5, 0, 0.5]) p.line([c.x + d * c.w * 0.6 - 4, y + 3, c.x + d * c.w * 0.6 + 3, y + 10], '#7c879d', 1.8)
      if (c.kind === 'drift') for (const side of [-1, 1]) p.poly([c.x + side * (half + 11), y + 6, c.x + side * (half + 3), y + 1, c.x + side * (half + 3), y + 11], '#fff0c9')
      if (c.kind === 'spring') {
        p.line([c.x - 9, y + 1, c.x + 9, y - 3, c.x - 9, y - 7, c.x + 9, y - 11], '#7d8796', 3)
        p.rect(c.x - 13, y - 16, 26, 6, HUES[0]!.face, 3)
      }
      if (c.star) {
        p.fade(0.5, () => p.glow(c.x, y - 34, 22, '#ffe27a'))
        p.star(c.x, y - 34, 11, '#ffd34d', 5, 0.5, ctx.reduced ? 0 : Math.sin(s.time * 2 + c.phase) * 0.3)
      }
    }
    const frog = (p: Pen, x: number, y: number) => p.at(x, y, () => {
      const up = s.vy > 0
      for (const side of [-1, 1]) {
        if (up) p.line([side * 9, -4, side * 13, 9], HUES[2]!.edge, 6)
        else p.oval(side * 13, -4, 8, 5, HUES[2]!.edge)
      }
      p.oval(0, -14, 16, 14, HUES[2]!.face)
      p.oval(0, -9, 10, 8, '#d9f5c9')
      for (const side of [-1, 1]) {
        p.circle(side * 8 + face * 2, -27, 7, HUES[2]!.face)
        p.circle(side * 8 + face * 2, -27, 4.6, '#ffffff')
        p.circle(side * 8 + face * 3.4, -27, 2.4, '#1d2b1d')
      }
      p.arc(face * 3, -18, 6, 0.3, Math.PI - 0.3, '#2b6b32', 2)
    }, 0, 1 + squash * 0.25, 1 - squash * 0.3)
    return {
      state: s,
      live: true,
      down: (x) => void (drag = { from: x, push: 0 }),
      move(x) {
        if (!drag) return
        // The start of the drag follows the finger, so turning round is quick.
        drag.from = clamp(drag.from, x - 46, x + 46)
        drag.push = clamp((x - drag.from) / 34, -1, 1)
      },
      up: () => void (drag = null),
      key(k) {
        if (k === 'left' || k === 'right') key = k === 'left' ? -1 : 1
        return true
      },
      keyup(k) {
        if (k === 'left' || k === 'right') key = 0
      },
      update(dt) {
        const push = drag?.push || key
        const events = step(s, dt, push, rng)
        if (Math.abs(push) > 0.2) face = Math.sign(push)
        squash = Math.max(0, squash - dt * 5)
        cam += (Math.max(0, s.top - (H - 90 - EYE)) - cam) * Math.min(1, dt * 9)
        for (const e of events) {
          if (e === 'over') {
            sfx.lose()
            ctx.end({ score: score(s), lines: [`${t.height} ${Math.floor(s.top / 10)} m`, `${t.stars} ${s.stars}`] })
          } else if (e === 'star') {
            sfx.good(s.stars % 9)
            fx.burst(s.x, Y(s.y) - 20, '#ffe27a', 10, 130)
          } else {
            squash = 1
            sfx.tone(e === 'spring' ? 330 : e === 'thin' ? 210 : 260, e === 'spring' ? 300 : 90, { type: 'sine', vol: 0.35, slide: e === 'spring' ? 990 : 420 })
            if (e === 'thin') fx.burst(s.x, Y(s.y), '#d3d9e4', 12, 110)
          }
        }
        if (Math.floor(s.top / 2500) > told) {
          told = Math.floor(s.top / 2500)
          ctx.say(`${t.height} ${told * 250} m`)
        }
        hud()
      },
      draw(p) {
        p.rect(0, 0, W, H, sky(cam))
        const night = clamp((cam - 8000) / 5000, 0, 1)
        const r = new Rng(3)
        if (night) for (let i = 0; i < 50; i++) p.fade(night * r.range(0.3, 0.9), () => p.circle(r.range(0, W), (r.range(0, H) + cam * 0.06) % H, r.range(0.7, 1.9), '#ffffff'))
        // Far clouds move slower than near ones.
        const far = new Rng(8)
        for (let i = 0; i < 7; i++) {
          const y = ((far.range(0, 760) + cam * 0.35) % 760) - 60
          const x = far.range(0, W)
          const size = far.range(26, 50)
          p.fade(0.25, () => {
            p.oval(x, y, size * 1.6, size * 0.42, '#ffffff')
            p.oval(x + size * 0.4, y - size * 0.24, size * 0.8, size * 0.38, '#ffffff')
          })
        }
        for (const c of s.clouds) cloud(p, c)
        // Half out on one side shows half in on the other.
        for (const x of [s.x - 360, s.x, s.x + 360]) if (x > -30 && x < W + 30) frog(p, x, Y(s.y))
        if (ctx.best > 0 && Y(ctx.best * 10) > 0 && Y(ctx.best * 10) < H) p.fade(0.5, () => p.line([0, Y(ctx.best * 10), W, Y(ctx.best * 10)], '#ffffff', 2))
      },
    }
  },
})
