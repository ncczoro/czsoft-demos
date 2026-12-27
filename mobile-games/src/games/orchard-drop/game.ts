import { clamp, define, H, W, word, type Pen } from '../../engine/index.ts'
import { drop, FLOOR, LEFT, LINE, RADII, RIGHT, start, step } from './rules.ts'

/** face, shade, light and leaf of each fruit, small to large. */
const SKINS: [string, string, string, string][] = [
  ['#5b6fd6', '#38489c', '#a9b6ff', '#4a7a3a'],
  ['#d8344c', '#97182c', '#ff9aa9', '#3f8f3f'],
  ['#8fc93a', '#5d8f16', '#d6f29b', '#3f7f2f'],
  ['#f59a2f', '#b8650d', '#ffd49a', '#3f8f3f'],
  ['#8c4fc4', '#5d2c8a', '#d0a6f5', '#4a8a3a'],
  ['#e2483d', '#a02a22', '#ffa79f', '#4a8a3a'],
  ['#f7b089', '#cf7a52', '#ffe0cd', '#4a8a3a'],
  ['#f2d13c', '#b9960f', '#fff2ac', '#3f8f3f'],
  ['#e9c57c', '#b28a40', '#fbeac3', '#6f8f3a'],
  ['#3f9f52', '#1f6a31', '#a8e3ae', '#2f6f2f'],
]

function drawFruit(p: Pen, kind: number, x: number, y: number, turn: number, scale = 1): void {
  const r = RADII[kind]!
  const [face, edge, light, leaf] = SKINS[kind]!
  p.at(x, y, () => {
    p.circle(0, 0, r, edge)
    p.circle(-r * 0.04, -r * 0.05, r * 0.93, face)
    if (kind === 3 || kind === 8) for (let i = 0; i < 9; i++) p.circle(Math.cos(i * 2.4) * r * (0.2 + i * 0.07), Math.sin(i * 2.4) * r * (0.2 + i * 0.07), r * 0.035, edge)
    if (kind === 8) for (const a of [-0.9, -0.3, 0.3, 0.9]) p.at(0, 0, () => p.arc(0, 0, r * 0.82, -0.5 + a, 0.2 + a, light, r * 0.04), a)
    if (kind === 6) p.arc(r * 0.35, 0, r * 0.95, Math.PI * 0.75, Math.PI * 1.25, edge, r * 0.05)
    if (kind === 7) for (const [a, b] of [[-0.4, 0.3], [0.1, -0.1], [0.45, 0.4], [-0.1, 0.55]]) p.poly([a! * r, b! * r - r * 0.09, a! * r + r * 0.09, b! * r, a! * r, b! * r + r * 0.09, a! * r - r * 0.09, b! * r], edge)
    if (kind === 9) {
      for (let i = 0; i < 7; i++) {
        const a = (i / 7) * Math.PI * 2
        p.line([Math.cos(a) * r * 0.15, Math.sin(a) * r * 0.15, Math.cos(a + 0.12) * r * 0.5, Math.sin(a + 0.12) * r * 0.5, Math.cos(a - 0.05) * r * 0.86, Math.sin(a - 0.05) * r * 0.86], edge, r * 0.1)
      }
    }
    // Stalk and leaf turn with the fruit; the light does not.
    p.line([0, -r * 0.72, r * 0.08, -r * 1.02], '#6b4a26', Math.max(2, r * 0.08))
    p.oval(r * 0.28, -r * 0.88, r * 0.26, r * 0.12, leaf!, -0.35)
  }, turn, scale)
  p.fade(0.75, () => p.oval(x - r * 0.38 * scale, y - r * 0.42 * scale, r * 0.2 * scale, r * 0.12 * scale, light!, -0.7))
}

export default define({
  id: 'orchard-drop',
  bg: '#2c4a35',
  text: {
    en: {
      title: 'Orchard Drop',
      how: ['Slide to aim, let go to drop.', 'Two equal fruits become a bigger one. Stay below the line.'],
      next: 'Next',
      made: 'Made',
      names: ['blueberry', 'cherry', 'lime', 'orange', 'plum', 'apple', 'peach', 'yellow melon', 'rock melon', 'watermelon'],
    },
    vi: {
      title: 'Thả Trái Cây',
      how: ['Trượt để ngắm, thả tay để rơi.', 'Hai quả giống nhau nhập thành quả lớn hơn. Đừng để tràn vạch.'],
      next: 'Tiếp theo',
      made: 'Được',
      names: ['việt quất', 'anh đào', 'chanh', 'cam', 'mận', 'táo', 'đào', 'dưa vàng', 'dưa lưới', 'dưa hấu'],
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(rng)
    let x = W / 2
    let wait = 0
    let push = 0
    let shown = -1
    const hud = () => {
      if (shown === s.score) return
      shown = s.score
      ctx.hud([word(lang, 'score'), s.score], [word(lang, 'best'), Math.max(ctx.best, s.score)])
    }
    hud()
    const aim = (to: number) => {
      const r = RADII[s.now]!
      x = clamp(to, LEFT + r, RIGHT - r)
    }
    const release = () => {
      if (wait > 0) return
      drop(s, x, rng)
      sfx.drop()
      wait = 0.55
      aim(x)
    }
    return {
      state: s,
      live: true,
      down: (px) => aim(px),
      move: (px) => aim(px),
      up(px, _y, _finger, cancelled) {
        if (cancelled) return
        aim(px)
        release()
      },
      key(key) {
        if (key === 'left' || key === 'right') return (push = key === 'left' ? -1 : 1), true
        if (key === 'ok' || key === 'down') return release(), true
        return false
      },
      keyup: (key) => {
        if (key === 'left' || key === 'right') push = 0
      },
      update(dt) {
        wait -= dt
        if (push) aim(x + push * 260 * dt)
        for (const f of step(s, dt)) {
          sfx.good(f.kind)
          fx.burst(f.x, f.y, SKINS[f.kind]![2], 8 + f.kind * 2, 90 + f.kind * 14)
          fx.note(`+${((f.kind + 1) * (f.kind + 2)) / 2}`, f.x, f.y - 10, '#ffffff', 18 + f.kind)
          if (f.kind > 3) ctx.say(`${t.made} ${t.names[f.kind]}. ${word(lang, 'score')} ${s.score}`)
        }
        hud()
        if (s.over) ctx.end({ score: s.score })
      },
      draw(p) {
        p.still('orchard', (q) => {
          q.sky('#bfe3d3', '#8cc3a0', '#3f6b4a')
          for (const [cx, cy, r] of [[40, 90, 70], [130, 60, 60], [240, 80, 76], [340, 60, 64]]) {
            q.circle(cx!, cy!, r!, '#6fae7d')
            q.circle(cx! - 12, cy! - 10, r! * 0.8, '#7dbb88')
          }
          q.rect(0, 560, W, 80, '#345c40')
          q.rect(LEFT - 14, LINE - 6, RIGHT - LEFT + 28, FLOOR - LINE + 26, '#7a5332', 20)
          q.rect(LEFT - 8, LINE - 6, RIGHT - LEFT + 16, FLOOR - LINE + 16, '#9a6d44', 16)
          q.rect(LEFT, LINE - 6, RIGHT - LEFT, FLOOR - LINE + 6, '#f3e6cd', 8)
          for (let y = LINE + 40; y < FLOOR; y += 48) q.rect(LEFT, y, RIGHT - LEFT, 2, '#e7d5b4')
        })
        const near = Math.min(1, s.danger / 60)
        for (let i = LEFT + 4; i < RIGHT - 8; i += 18) p.rect(i, LINE - 1.5, 10, 3, near > 0 ? '#d8344c' : 'rgb(122 83 50 / 0.45)', 1.5)
        const r = RADII[s.now]!
        if (wait <= 0) {
          p.rect(x - 1, LINE - 50 + r, 2, FLOOR - LINE + 40 - r, 'rgb(90 60 34 / 0.22)')
          drawFruit(p, s.now, x, LINE - 60, 0)
        }
        for (const f of s.fruit) drawFruit(p, f.kind, f.x, f.y, f.turn, f.age < 8 ? 0.8 + f.age * 0.025 : 1)
        p.rect(280, 8, 72, 66, 'rgb(20 45 30 / 0.55)', 14)
        p.text(t.next, 316, 21, 12, '#ffffff', { weight: 600, max: 66 })
        drawFruit(p, s.next, 316, 50, 0, 14 / RADII[s.next]!)
        if (near) p.fade(near * 0.25, () => p.rect(0, 0, W, H, '#d8344c'))
      },
    }
  },
})
