import { define, H, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { RIDER_Y, score, start, steer, step, type Thing } from './rules.ts'

const ROAD = 232
const LANE = ROAD / 3
const laneX = (lane: number) => W / 2 + (lane - 1) * LANE

export default define({
  id: 'lane-rush',
  bg: '#7fa35c',
  text: {
    en: {
      title: 'Lane Rush',
      how: ['Swipe, or tap a side, to change lanes.', 'Collect coins and do not hit anything.'],
      coins: 'Coins',
    },
    vi: {
      title: 'Lách Làn',
      how: ['Vuốt, hoặc chạm bên trái hay phải, để đổi làn.', 'Nhặt xu và tránh mọi vật cản.'],
      coins: 'Xu',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(rng)
    let swiped = false
    let shown = -1
    const hud = () => {
      if (shown === score(s)) return
      shown = score(s)
      ctx.hud([word(lang, 'score'), shown], [t.coins, s.coins], [word(lang, 'best'), Math.max(ctx.best, shown)])
    }
    hud()
    const go = (by: number) => {
      const before = s.lane
      steer(s, by)
      if (s.lane !== before) sfx.tone(360, 60, { type: 'sine', vol: 0.3, slide: 520 })
    }
    const thing = (p: Pen, kind: Exclude<Thing, null>, x: number, y: number, n: number) => {
      const hue = HUES[[0, 3, 4, 6, 1][n % 5]!]!
      if (kind === 'coin') {
        const wide = ctx.reduced ? 1 : Math.abs(Math.cos(s.far / 60 + n))
        p.at(x, y, () => {
          p.circle(0, 0, 14, '#c98a12')
          p.circle(0, 0, 11.5, '#ffd34d')
          p.star(0, 0, 6.5, '#c98a12')
        }, 0, Math.max(0.15, wide), 1)
      } else if (kind === 'cone') {
        p.rect(x - 17, y + 8, 34, 7, '#c24f12', 3)
        p.poly([x - 11, y + 10, x + 11, y + 10, x + 3, y - 17, x - 3, y - 17], '#ff7b2e')
        p.poly([x - 8, y + 1, x + 8, y + 1, x + 5.5, y - 7, x - 5.5, y - 7], '#ffffff')
      } else {
        const long = kind === 'van' ? 92 : 76
        const wide = kind === 'van' ? 48 : 44
        p.rect(x - wide / 2 + 3, y - long / 2 + 6, wide, long, 'rgb(0 0 0 / 0.25)', 10)
        for (const side of [-1, 1]) for (const dy of [-0.3, 0.3]) p.rect(x + side * (wide / 2) - 4, y + dy * long - 8, 8, 17, '#15181e', 3)
        p.rect(x - wide / 2, y - long / 2, wide, long, hue.face, 11)
        if (kind === 'van') {
          p.rect(x - wide / 2 + 5, y - long / 2 + 5, wide - 10, long - 30, hue.light, 5)
          for (const dy of [0.25, 0.5, 0.75]) p.rect(x - wide / 2 + 5, y - long / 2 + 5 + (long - 30) * dy, wide - 10, 2, hue.face)
        } else p.rect(x - wide / 2 + 6, y - 14, wide - 12, 30, hue.light, 7)
        p.rect(x - wide / 2 + 6, y + long / 2 - 23, wide - 12, 11, '#22303f', 4)
        for (const side of [-1, 1]) p.rect(x + side * (wide / 2 - 8) - 5, y - long / 2 + 1, 10, 5, '#ff5548', 2)
      }
    }
    return {
      state: s,
      live: true,
      down: () => void (swiped = false),
      swipe(dir) {
        if (dir === 'left' || dir === 'right') {
          go(dir === 'left' ? -1 : 1)
          swiped = true
        }
      },
      tap(x) {
        if (!swiped) go(x < W / 2 ? -1 : 1)
      },
      key: () => false,
      update(dt) {
        const got = step(s, dt, rng)
        hud()
        if (got === 'coin') {
          sfx.good(s.coins % 10)
          fx.burst(laneX(s.x), RIDER_Y - 20, '#ffe08a', 8, 110)
          if (s.coins % 10 === 0) ctx.say(`${t.coins} ${s.coins}`)
        }
        if (got === 'crash') {
          sfx.hit()
          fx.shake(10)
          fx.burst(laneX(s.x), RIDER_Y - 10, '#ffffff', 20, 200)
          ctx.end({ score: score(s), lines: [`${t.coins} ${s.coins}`] })
        }
      },
      draw(p) {
        p.still('road', (q) => {
          q.rect(0, 0, W, H, '#8bb266')
          q.rect(W / 2 - ROAD / 2 - 14, 0, ROAD + 28, H, '#d9cdb4')
          q.rect(W / 2 - ROAD / 2 - 4, 0, ROAD + 8, H, '#b9ac92')
          q.rect(W / 2 - ROAD / 2, 0, ROAD, H, '#4d535f')
        })
        for (let y = (s.far % 80) - 80; y < H; y += 80) for (const x of [-0.5, 0.5]) p.rect(W / 2 + x * LANE - 2.5, y, 5, 42, 'rgb(255 255 255 / 0.55)', 2)
        // Trees and houses along the way, always the same for the same stretch of road.
        const first = Math.floor((s.far - 140) / 110)
        for (let i = first; i < first + 9; i++) {
          const y = RIDER_Y + s.far - i * 110
          const r = new Rng(i * 13 + 5)
          for (const side of [-1, 1]) {
            const x = W / 2 + side * (ROAD / 2 + 38)
            if (r.chance(0.6)) {
              const size = r.range(17, 25)
              p.circle(x + 3, y + 5, size, 'rgb(0 0 0 / 0.18)')
              p.circle(x, y, size, '#3f7d45')
              p.circle(x - 4, y - 4, size * 0.66, '#5b9d5a')
            } else {
              const hue = HUES[r.int(8)]!
              p.rect(x - 19, y - 24, 42, 52, 'rgb(0 0 0 / 0.18)', 4)
              p.rect(x - 22, y - 28, 42, 52, hue.face, 4)
              p.rect(x - 1.5, y - 28, 3, 52, hue.edge)
              p.rect(x - 22, y - 28, 21, 52, 'rgb(255 255 255 / 0.18)', 4)
            }
          }
        }
        for (const row of s.rows) {
          const y = RIDER_Y - (row.at - s.far)
          if (y < -80 || y > H + 80) continue
          row.things.forEach((kind, lane) => kind && thing(p, kind, laneX(lane), y, Math.floor(row.at) + lane))
        }
        // The courier, leaning into the turn.
        p.at(laneX(s.x), RIDER_Y, () => {
          p.oval(3, 6, 15, 36, 'rgb(0 0 0 / 0.25)')
          p.rect(-3, -36, 6, 18, '#15181e', 3)
          p.rect(-3, 18, 6, 18, '#15181e', 3)
          p.line([-15, -20, 15, -20], '#2a2f3a', 4)
          p.rect(-6, -26, 12, 48, HUES[0]!.face, 6)
          p.rect(-14, 6, 28, 26, '#f2b13d', 5)
          p.rect(-14, 16, 28, 5, '#c57f12')
          p.oval(0, -4, 13, 11, '#2f6fc4')
          p.line([-12, -5, -14, -19], '#2f6fc4', 6)
          p.line([12, -5, 14, -19], '#2f6fc4', 6)
          p.circle(0, -8, 9, '#ffffff')
          p.arc(0, -8, 9, -2.4, -0.7, '#22303f', 4)
        }, (s.lane - s.x) * 0.4)
      },
    }
  },
})
