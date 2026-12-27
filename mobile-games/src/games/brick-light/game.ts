import { define, H, HUES, Rng, W, word } from '../../engine/index.ts'
import { BALL_R, BRICK_H, BRICK_W, launch, left, PADDLE_Y, start, step, width } from './rules.ts'

const TINT = [3, 6, 2, 1, 0, 5, 4, 7]

export default define({
  id: 'brick-light',
  bg: '#0d1428',
  levels: true,
  text: {
    en: {
      title: 'Brick Light',
      how: ['Slide to move, lift to send the ball.', 'Break every brick. The edge of the bar sends the ball off at an angle.'],
      bricks: 'Bricks',
      ready: 'Lift to start',
      gifts: { wide: 'Wide bar', more: 'Three balls', slow: 'Slower' },
    },
    vi: {
      title: 'Gạch Ánh Sáng',
      how: ['Trượt để di chuyển, nhấc tay để bắn bóng.', 'Phá hết gạch. Mép thanh sẽ hất bóng đi chéo.'],
      bricks: 'Gạch',
      ready: 'Nhấc tay để bắt đầu',
      gifts: { wide: 'Thanh dài', more: 'Ba bóng', slow: 'Chậm lại' },
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(ctx.level)
    let push = 0
    let grab = 0
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [t.bricks, left(s)], [word(lang, 'lives'), s.lives], [word(lang, 'score'), s.score])
    hud()
    return {
      state: s,
      live: true,
      down(x) {
        // The bar moves with the finger, not to it, so a finger never hides it.
        grab = x - s.x
      },
      move: (x) => void (s.x = x - grab),
      up: () => launch(s),
      key(key) {
        if (key === 'left' || key === 'right') return (push = key === 'left' ? -1 : 1), true
        if (key === 'ok' || key === 'up') return launch(s), true
        return false
      },
      keyup: (key) => {
        if (key === 'left' || key === 'right') push = 0
      },
      update(dt) {
        s.x += push * 460 * dt
        let changed = false
        for (const e of step(s, dt, rng)) {
          if (e.kind === 'gift') {
            sfx.good(6)
            fx.note(t.gifts[e.gift], s.x, PADDLE_Y - 34, '#ffffff', 19)
            ctx.say(t.gifts[e.gift])
          } else if (e.kind === 'hit') {
            changed = true
            sfx.tone(440 + (600 - e.y) * 0.8, 60, { vol: 0.32 })
            fx.burst(e.x, e.y, HUES[TINT[Math.floor(e.y / 24) % 8]!]!.light, 5, 110)
          } else if (e.kind === 'paddle') sfx.tone(300, 50, { type: 'sine', vol: 0.4 })
          else if (e.kind === 'steel') sfx.tone(980, 40, { type: 'square', vol: 0.12 })
          else if (e.kind === 'lost') {
            changed = true
            sfx.bad()
            fx.shake(6)
            ctx.say(`${word(lang, 'lives')} ${s.lives}`)
          }
        }
        if (!changed) return
        hud()
        if (!left(s)) ctx.end({ won: true, next: true, score: s.score, delay: 900 })
        else if (!s.lives) ctx.end({ won: false, title: word(lang, 'over'), score: s.score })
      },
      draw(p) {
        p.still('hall', (q) => {
          q.sky('#1c2a55', '#111b3a', '#0d1428')
          const r = new Rng(9)
          for (let i = 0; i < 44; i++) q.fade(r.range(0.15, 0.5), () => q.circle(r.range(0, W), r.range(50, H), r.range(0.6, 1.8), '#9fb8ff'))
          q.rect(0, 0, W, 46, '#0a1022')
          q.rect(0, 40, W, 6, '#4b5f9a')
          q.rect(0, 40, 6, H, '#4b5f9a')
          q.rect(W - 6, 40, 6, H, '#4b5f9a')
        })
        for (const b of s.bricks) {
          if (b.hits >= 9) {
            p.tile(b.x + 1, b.y, BRICK_W - 4, BRICK_H - 4, { face: '#8b95ab', edge: '#525b70', light: '#dfe5f2' }, 4, 4)
            p.line([b.x + 8, b.y + 12, b.x + 14, b.y + 4], '#525b70', 2)
            p.line([b.x + 20, b.y + 12, b.x + 26, b.y + 4], '#525b70', 2)
            continue
          }
          p.tile(b.x + 1, b.y, BRICK_W - 4, BRICK_H - 4, HUES[TINT[b.row % 8]!]!, 4, 4)
          // Dots show how many hits are left.
          if (b.hits > 1) for (let i = 0; i < b.hits; i++) p.circle(b.x + BRICK_W / 2 - 1 + (i - (b.hits - 1) / 2) * 5.5, b.y + 9, 1.9, '#ffffff')
        }
        for (const g of s.gifts) {
          p.rect(g.x - 19, g.y - 9, 38, 20, '#ffffff', 10)
          const ink = '#1c2a55'
          if (g.kind === 'wide') p.line([g.x - 12, g.y + 1, g.x + 12, g.y + 1], ink, 5)
          else if (g.kind === 'more') for (const d of [-9, 0, 9]) p.circle(g.x + d, g.y + 1, 3.6, ink)
          else {
            p.ring(g.x, g.y + 1, 6, ink, 2.2)
            p.line([g.x, g.y - 2, g.x, g.y + 1, g.x + 3, g.y + 2], ink, 2)
          }
        }
        const w = width(s)
        p.tile(s.x - w / 2, PADDLE_Y, w, 13, HUES[1]!, 6.5, 4)
        for (const b of s.balls) {
          if (!s.held && !ctx.reduced) for (let i = 1; i < 5; i++) p.fade(0.3 - i * 0.06, () => p.circle(b.x - b.vx * i * 0.011, b.y - b.vy * i * 0.011, BALL_R - i, '#fff3b0'))
          p.circle(b.x, b.y, BALL_R, '#fff3b0')
          p.circle(b.x - 2, b.y - 2, 2.4, '#ffffff')
        }
        if (s.held) p.text(t.ready, W / 2, 470, 20, '#dbe4ff', { weight: 600 })
      },
    }
  },
})
