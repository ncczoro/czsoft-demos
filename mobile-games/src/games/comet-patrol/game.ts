import { define, H, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { RADIUS, start, steer, step, type Gift, type Rock } from './rules.ts'

const STONE = ['#8a7f9e', '#7f8ea6', '#a08a7c']

export default define({
  id: 'comet-patrol',
  bg: '#0a1024',
  text: {
    en: {
      title: 'Comet Patrol',
      how: ['Slide to steer. The ship shoots by itself.', 'Break the comets, dodge what is left, and beat the big one in every fourth wave.'],
      wave: 'Wave',
      boss: 'The big one!',
      down: 'It is gone!',
      gifts: { twin: 'More shots', shield: 'Shield', life: 'Extra life' },
    },
    vi: {
      title: 'Tuần Tra Sao Chổi',
      how: ['Trượt để lái. Tàu tự bắn.', 'Bắn vỡ sao chổi, né mảnh vỡ và hạ con trùm ở mỗi đợt thứ tư.'],
      wave: 'Đợt',
      boss: 'Trùm đến rồi!',
      down: 'Đã hạ!',
      gifts: { twin: 'Thêm đạn', shield: 'Khiên', life: 'Thêm mạng' },
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start()
    const held = { left: false, right: false, up: false, down: false }
    let grab = { x: 0, y: 0 }
    let lean = 0
    let banner = { text: '', left: 0 }
    let shown = ''
    const hud = () => {
      const now = `${s.wave}|${s.score}|${s.lives}`
      if (now === shown) return
      shown = now
      ctx.hud([t.wave, s.wave], [word(lang, 'score'), s.score], [word(lang, 'lives'), s.lives], [word(lang, 'best'), Math.max(ctx.best, s.score)])
    }
    hud()
    const rock = (p: Pen, r: Rock) => {
      const size = RADIUS[r.size]!
      const look = new Rng(r.seed)
      const points: number[] = []
      const dents: number[] = []
      for (let i = 0; i < 9; i++) {
        const a = (i / 9) * Math.PI * 2
        const d = size * look.range(0.86, 1.12)
        points.push(Math.cos(a) * d, Math.sin(a) * d)
      }
      for (let i = 0; i < 3; i++) dents.push(look.range(-0.5, 0.5) * size, look.range(-0.5, 0.5) * size, look.range(0.12, 0.24) * size)
      const speed = Math.hypot(r.vx, r.vy) || 1
      for (let i = 1; i < 4; i++) p.fade(0.17 - i * 0.04, () => p.circle(r.x - (r.vx / speed) * size * i * 0.55, r.y - (r.vy / speed) * size * i * 0.55, size * (1 - i * 0.18), '#8fc4ff'))
      p.at(r.x, r.y, () => {
        p.poly(points, STONE[r.seed % 3]!)
        for (let i = 0; i < 9; i += 3) p.circle(dents[i]!, dents[i + 1]!, dents[i + 2]!, 'rgb(0 0 0 / 0.2)')
      }, ctx.reduced ? 0 : s.time * r.turn)
    }
    const gift = (p: Pen, kind: Gift, x: number, y: number) => {
      const c = { twin: '#ffd34d', shield: '#7fd4ff', life: '#ff7d8f' }[kind]
      p.circle(x, y, 16, 'rgb(255 255 255 / 0.16)')
      p.ring(x, y, 15, c, 3)
      if (kind === 'twin') for (const d of [-5, 5]) p.rect(x + d - 2, y - 7, 4, 14, c, 2)
      else if (kind === 'life') p.heart(x, y, 8, c)
      else p.poly([x - 7, y - 7, x, y - 9, x + 7, y - 7, x + 6, y + 3, x, y + 9, x - 6, y + 3], c)
    }
    return {
      state: s,
      live: true,
      down: (x, y) => void (grab = { x: x - s.x, y: y - s.y }),
      move(x, y) {
        lean = x - grab.x - s.x
        steer(s, x - grab.x, y - grab.y)
      },
      key(key) {
        if (key === 'left' || key === 'right' || key === 'up' || key === 'down') return (held[key] = true)
        return key === 'ok'
      },
      keyup(key) {
        if (key === 'left' || key === 'right' || key === 'up' || key === 'down') held[key] = false
      },
      update(dt) {
        const kx = Number(held.right) - Number(held.left)
        const ky = Number(held.down) - Number(held.up)
        if (kx || ky) {
          steer(s, s.x + kx * 330 * dt, s.y + ky * 270 * dt)
          lean = kx * 5
        }
        lean *= 0.86
        banner.left = Math.max(0, banner.left - dt)
        for (const e of step(s, dt, rng)) {
          if (e.kind === 'shot') sfx.tone(920, 45, { type: 'triangle', vol: 0.07, slide: 500 })
          else if (e.kind === 'split' || e.kind === 'broken') {
            sfx.noise(110, 0.22, e.kind === 'split' ? 500 : 900)
            fx.burst(e.x, e.y, '#c9d6f0', 9, 140)
          } else if (e.kind === 'gift') {
            sfx.good(5)
            fx.note(t.gifts[e.gift], e.x, e.y - 24, '#ffffff', 18)
            ctx.say(t.gifts[e.gift])
          } else if (e.kind === 'shield' || e.kind === 'hurt' || e.kind === 'over') {
            sfx.hit()
            fx.shake(9)
            fx.burst(s.x, s.y, e.kind === 'shield' ? '#7fd4ff' : '#ffb36b', 22, 220)
            ctx.say(`${word(lang, 'lives')} ${s.lives}`)
            if (e.kind === 'over') ctx.end({ score: s.score, lines: [`${t.wave} ${s.wave}`], delay: 900 })
          } else if (e.kind === 'bossdown') {
            sfx.win()
            for (let i = 0; i < 4; i++) fx.burst(e.x + (i - 1.5) * 22, e.y, HUES[i]!.light, 16, 240)
            banner = { text: t.down, left: 1.6 }
          } else {
            banner = { text: e.kind === 'boss' ? t.boss : `${t.wave} ${s.wave}`, left: 1.6 }
            sfx.tone(e.kind === 'boss' ? 150 : 520, 320, { type: 'triangle', vol: 0.4, slide: e.kind === 'boss' ? 90 : 780 })
            ctx.say(banner.text)
          }
        }
        hud()
      },
      draw(p) {
        p.still('sky', (q) => {
          q.sky('#0a1024', '#141a3f', '#2a2152')
          q.fade(0.55, () => q.at(60, 170, () => q.glow(0, 0, 100, '#4b3a94'), -0.5, 2.1, 0.9))
          q.fade(0.45, () => q.at(310, 430, () => q.glow(0, 0, 100, '#2a62a0'), -0.4, 2.2, 1))
        })
        // Three layers of stars at different speeds give depth.
        const r = new Rng(5)
        for (let i = 0; i < 60; i++) {
          const depth = 1 + (i % 3)
          const y = (r.range(0, H) + (ctx.reduced ? 0 : s.time * 16 * depth)) % H
          p.fade(0.2 + depth * 0.2, () => p.circle(r.range(0, W), y, depth * 0.55, '#ffffff'))
        }
        for (const rk of s.rocks) rock(p, rk)
        for (const u of s.saucers) {
          p.oval(u.x, u.y - 4, 12, 11, '#b8f0ff')
          p.oval(u.x, u.y + 2, 25, 9, HUES[2]!.face)
          p.oval(u.x, u.y, 25, 7, HUES[2]!.light)
          for (const d of [-14, 0, 14]) p.circle(u.x + d, u.y + 3, 2.2, '#ffffff')
        }
        if (s.boss) {
          const b = s.boss
          for (let i = 0; i < 6; i++) p.fade(0.13, () => p.circle(b.x + Math.sin(s.time * 2 + i) * 8, b.y - i * 13, 44 - i * 4, '#ff9d5c'))
          p.circle(b.x, b.y, 45, '#7a4a5e')
          for (const [dx, dy, dr] of [[-20, 16, 9], [22, 20, 7], [4, 28, 6], [-30, -6, 6]] as const) p.circle(b.x + dx, b.y + dy, dr, '#5f3549')
          for (const side of [-1, 1]) {
            p.circle(b.x + side * 16, b.y - 6, 9, '#ffe98a')
            p.circle(b.x + side * 16 + Math.sign(s.x - b.x) * 2, b.y - 3, 4, '#2a0f1b')
            p.line([b.x + side * 27, b.y - 20, b.x + side * 8, b.y - 13], '#3d1c2b', 5)
          }
          p.rect(80, 14, 200, 8, 'rgb(255 255 255 / 0.2)', 4)
          p.rect(80, 14, 200 * (b.hp / b.max), 8, '#ff9d5c', 4)
        }
        for (const g of s.gifts) gift(p, g.kind, g.x, g.y)
        for (const shot of s.shots) p.rect(shot.x - 2, shot.y - 9, 4, 16, '#fff1a8', 2)
        for (const b of s.bolts) {
          p.circle(b.x, b.y, 7.5, 'rgb(255 110 90 / 0.4)')
          p.circle(b.x, b.y, 4.5, '#ffd2c2')
        }
        if (s.lives > 0) p.fade(s.safe && !ctx.reduced && Math.floor(s.time * 6) % 2 ? 0.45 : 1, () => p.at(s.x, s.y, () => {
          const flame = ctx.reduced ? 12 : 11 + Math.sin(s.time * 40) * 3
          p.poly([-5, 12, 5, 12, 0, 14 + flame], '#ff9d3c')
          p.poly([-3, 12, 3, 12, 0, 12 + flame * 0.6], '#fff1a8')
          p.poly([-18, 13, -5, -2, -5, 11], HUES[3]!.edge)
          p.poly([18, 13, 5, -2, 5, 11], HUES[3]!.edge)
          p.poly([0, -20, 8, -2, 7, 13, -7, 13, -8, -2], '#eef4ff')
          p.oval(0, -3, 3.6, 6, HUES[3]!.face)
          if (s.shield) p.ring(0, 0, 25, '#7fd4ff', 3)
        }, Math.max(-0.35, Math.min(0.35, lean * 0.05))))
        if (banner.left) p.fade(Math.min(1, banner.left * 2), () => p.text(banner.text, W / 2, 250, 32, '#ffffff', { weight: 800 }))
      },
    }
  },
})
