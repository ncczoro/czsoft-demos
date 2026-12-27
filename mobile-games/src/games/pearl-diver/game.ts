import { clamp, define, H, HUES, Rng, W, type Pen } from '../../engine/index.ts'
import { AIR, depth, DIVES, FLOOR, start, step, STING, SURFACE, type Jelly } from './rules.ts'

const mix = (a: number, b: number, k: number) => Math.round(a + (b - a) * k)
/** The water gets darker on the way down. */
const water = (y: number) => {
  const k = clamp((y - SURFACE) / (FLOOR - SURFACE), 0, 1)
  return `rgb(${mix(46, 7, k)} ${mix(160, 26, k)} ${mix(196, 62, k)})`
}

export default define({
  id: 'pearl-diver',
  bg: '#0b3450',
  text: {
    en: {
      title: 'Pearl Diver',
      how: ['Hold and drag to swim. Touch shells to take their pearls.', 'Deep pearls are worth more, but a full bag is slow.', 'Bring them up before the air runs out. You have three dives.'],
      banked: 'Safe',
      bag: 'Bag',
      dive: 'Dive',
      depth: 'Depth',
      safe: 'Safe: +',
      faint: 'Out of air! The bag is lost.',
      air: '+7 air',
      low: 'Little air left',
      over: 'Day is done',
    },
    vi: {
      title: 'Thợ Lặn Mò Ngọc',
      how: ['Giữ và kéo tay để bơi. Chạm vào vỏ trai để lấy ngọc.', 'Ngọc ở sâu quý hơn, nhưng túi đầy thì bơi chậm.', 'Mang ngọc lên trước khi hết hơi. Bạn có ba lượt lặn.'],
      banked: 'Đã giữ',
      bag: 'Trong túi',
      dive: 'Lượt lặn',
      depth: 'Độ sâu',
      safe: 'Đã giữ: +',
      faint: 'Hết hơi! Mất cả túi ngọc.',
      air: '+7 hơi',
      low: 'Sắp hết hơi',
      over: 'Hết ngày',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, t } = ctx
    const s = start(rng)
    const held = { left: false, right: false, up: false, down: false }
    let finger: { x: number; y: number } | null = null
    let cam = 0
    let face = 1
    let shown = ''
    const sum = () => s.bag.reduce((a, b) => a + b, 0)
    const hud = () => {
      const now = `${s.banked}|${sum()}|${s.dive}|${depth(s.y)}`
      if (now === shown) return
      shown = now
      ctx.hud([t.banked, s.banked], [t.bag, sum()], [t.dive, `${Math.min(s.dive, DIVES)}/${DIVES}`], [t.depth, `${depth(s.y)} m`])
    }
    hud()
    const jelly = (p: Pen, j: Jelly) => {
      const beat = ctx.reduced ? 0 : Math.sin(s.time * 3 + j.phase) * 2
      p.fade(0.5, () => p.glow(j.x, j.y, 44, '#ff9de0'))
      for (let i = -2; i <= 2; i++) {
        const sway = ctx.reduced ? 0 : Math.sin(s.time * 2.4 + i + j.phase) * 4
        p.line([j.x + i * 6, j.y + 6, j.x + i * 6 + sway, j.y + 18, j.x + i * 6 - sway, j.y + 30], '#f5b8e8', 2.2)
      }
      p.shape('#e783cf', (c) => {
        c.moveTo(j.x - 18 - beat, j.y + 8)
        c.bezierCurveTo(j.x - 18, j.y - 24 + beat, j.x + 18, j.y - 24 + beat, j.x + 18 + beat, j.y + 8)
        c.quadraticCurveTo(j.x, j.y + 14, j.x - 18 - beat, j.y + 8)
      })
      p.oval(j.x - 5, j.y - 6, 6, 3.5, '#ffd9f4', -0.5)
    }
    return {
      state: s,
      live: true,
      down: (x, y) => void (finger = { x, y }),
      move: (x, y) => void (finger = { x, y }),
      up: () => void (finger = null),
      key(key) {
        if (key === 'left' || key === 'right' || key === 'up' || key === 'down') return (held[key] = true)
        return key === 'ok'
      },
      keyup(key) {
        if (key === 'left' || key === 'right' || key === 'up' || key === 'down') held[key] = false
      },
      update(dt) {
        let dx = Number(held.right) - Number(held.left)
        let dy = Number(held.down) - Number(held.up)
        if (finger) {
          dx = (finger.x - s.x) / 60
          dy = (finger.y - (s.y - cam)) / 60
        }
        const long = Math.max(1, Math.hypot(dx, dy))
        const events = step(s, dt, dx / long, dy / long)
        if (Math.abs(s.vx) > 12) face = Math.sign(s.vx)
        cam += (clamp(s.y - 270, 0, FLOOR - H + 60) - cam) * Math.min(1, dt * 6)
        for (const e of events) {
          if (e.kind === 'pearl') {
            sfx.good(Math.min(9, s.bag.length))
            fx.note(`+${e.worth}`, e.x, e.y - cam - 18, '#ffffff', 18)
            fx.burst(e.x, e.y - cam, '#fff3e0', 8, 90)
          } else if (e.kind === 'sting') {
            sfx.bad()
            fx.shake(6)
            fx.note(`-${STING}`, s.x, s.y - cam - 26, '#ffb3e6', 20)
          } else if (e.kind === 'air') {
            sfx.tone(420, 260, { type: 'sine', vol: 0.4, slide: 840 })
            fx.note(t.air, s.x, s.y - cam - 28, '#c8f4ff', 18)
          } else if (e.kind === 'low') {
            sfx.tone(300, 200, { type: 'square', vol: 0.15 })
            ctx.say(t.low)
          } else if (e.kind === 'bank' && e.sum) {
            sfx.good(8)
            fx.note(`${t.safe}${e.sum}`, W / 2, 230, '#fff1b8', 26)
            ctx.say(`${t.safe}${e.sum}`)
          } else if (e.kind === 'faint') {
            sfx.lose()
            fx.shake(8)
            fx.note(t.faint, W / 2, 230, '#ffffff', 18)
            ctx.say(t.faint)
            finger = null
          } else if (e.kind === 'end') ctx.end({ title: t.over, score: s.banked, delay: 1100 })
        }
        hud()
      },
      draw(p) {
        // The sea in bands, each a little darker.
        for (let y = 0; y < H; y += 40) p.rect(0, y, W, 41, water(y + cam))
        const top = SURFACE - cam
        if (top > -40) {
          p.rect(0, 0, W, top, '#bfe6f2')
          p.circle(300, top - 74, 24, '#fff3c4')
          p.oval(90, top - 84, 44, 11, '#ffffff')
          p.oval(124, top - 78, 32, 9, '#ffffff')
          const wave = ctx.reduced ? 0 : s.time * 1.6
          p.shape('#6cc4d8', (c) => {
            c.moveTo(0, top + 9)
            for (let x = 0; x <= W; x += 12) c.lineTo(x, top + Math.sin(x / 26 + wave) * 3)
            c.lineTo(W, top + 9)
          })
          p.poly([150, top - 9, 214, top - 9, 203, top + 8, 161, top + 8], '#a8583a')
          p.rect(148, top - 13, 68, 6, '#cf7a50', 3)
          p.line([182, top - 13, 182, top - 46], '#7b4b2c', 3)
          p.poly([185, top - 45, 208, top - 20, 185, top - 20], '#fff6e4')
        }
        // Rocks and weed at both sides.
        const first = Math.floor((cam - 100) / 70)
        for (let i = first; i < first + 12; i++) {
          const y = i * 70 - cam
          if (y + cam < SURFACE + 90) continue
          const r = new Rng(i * 71 + 3)
          for (const side of [0, 1]) {
            const wide = r.range(14, 34)
            const x = side ? W : 0
            p.oval(x, y + r.range(0, 40), wide, r.range(34, 62), 'rgb(4 22 44 / 0.45)')
            if (r.chance(0.5)) for (let k = 0; k < 3; k++) {
              const sway = ctx.reduced ? 0 : Math.sin(s.time + i + k) * 5
              const wx = side ? W - 10 - k * 7 : 10 + k * 7
              p.line([wx, y + 62, wx + sway * 0.5, y + 40, wx + sway, y + 18 + k * 6], '#3f9a78', 4)
            }
          }
        }
        const ground = FLOOR - cam
        if (ground < H) {
          p.rect(0, ground, W, H - ground, '#c9ab78')
          p.oval(70, ground + 2, 90, 9, '#d8bd8c')
          p.oval(280, ground + 3, 110, 8, '#d8bd8c')
        }
        for (const v of s.vents) {
          const y = v.y - cam
          if (y < -60 || y > H + 60 || v.used) continue
          for (let i = 0; i < 6; i++) {
            const k = (i / 6 + (ctx.reduced ? 0 : s.time * 0.5)) % 1
            p.fade(1 - k * 0.7, () => p.ring(v.x + Math.sin(i * 2.1 + s.time * 2) * 9, y + 38 - k * 84, 4 + (i % 3) * 2.2, '#d6f6ff', 2))
          }
        }
        for (const shell of s.shells) {
          const y = shell.y - cam
          if (y < -30 || y > H + 30) continue
          const c = shell.worth >= 70 ? '#ffc9ec' : shell.worth >= 40 ? '#ffd98a' : shell.worth >= 20 ? '#bfe8ff' : '#ffffff'
          p.shape('#d98a6a', (k) => {
            k.moveTo(shell.x - 14, y + 2)
            k.quadraticCurveTo(shell.x, y + 18, shell.x + 14, y + 2)
          })
          p.shape('#f0b08e', (k) => {
            k.moveTo(shell.x - 14, y - 1)
            k.quadraticCurveTo(shell.x, y - 22, shell.x + 14, y - 1)
          })
          p.circle(shell.x, y + 1, 4 + Math.min(3, shell.worth / 24), c)
          p.circle(shell.x - 1.5, y - 0.5, 1.4, '#ffffff')
        }
        for (const j of s.jellies) if (j.y - cam > -50 && j.y - cam < H + 40) jelly(p, { ...j, y: j.y - cam })
        const dark = clamp((s.y - 700) / 900, 0, 0.55)
        const dy = s.y - cam
        if (dark) p.fade(dark, () => p.glow(s.x, dy, 150, '#9fe3ff'))
        const kick = ctx.reduced ? 0 : Math.sin(s.time * 9) * 5
        p.fade(s.safe && !ctx.reduced && Math.floor(s.time * 6) % 2 ? 0.45 : 1, () => p.at(s.x, dy, () => {
          p.line([-12, 2, -23, 3 + kick * 0.5], '#f0b48a', 5)
          p.line([-12, 5, -23, 7 - kick * 0.5], '#f0b48a', 5)
          p.poly([-22, 0 + kick * 0.5, -35, -3 + kick, -35, 6 + kick], HUES[1]!.face)
          p.poly([-22, 5 - kick * 0.5, -35, 4 - kick, -35, 13 - kick], HUES[1]!.face)
          p.rect(-14, -5, 23, 13, HUES[0]!.face, 6)
          p.rect(-11, -11, 14, 7, '#e8d27a', 3)
          p.circle(14, 0, 9, '#ffd9b0')
          p.rect(13, -5, 9, 8, '#173a52', 3)
          p.rect(15, -3.5, 5, 4, '#bfeaff', 2)
          // The bag, as full as it is.
          p.circle(-2, 13, 4 + Math.min(9, s.bag.length) * 0.8, '#8a6a45')
        }, clamp(s.vy / 260, -0.6, 0.6) * face, face, 1))
        const k = clamp(s.air / AIR, 0, 1)
        p.rect(60, 14, 240, 16, 'rgb(0 20 40 / 0.45)', 8)
        p.rect(62, 16, 236 * k, 12, s.air <= 12 ? HUES[0]!.face : '#8fe6ff', 6)
        for (const [bx, r] of [[40, 8], [51, 5]] as const) p.ring(bx, 22, r, '#d6f6ff', 2)
        p.text(Math.ceil(s.air), 322, 22.5, 16, '#ffffff')
      },
    }
  },
})
