import { define, H, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { MISTAKES, start, step, toggle, TUNNEL, where, type State } from './rules.ts'

export default define({
  id: 'signal-box',
  bg: '#86b36a',
  levels: true,
  text: {
    en: {
      title: 'Signal Box',
      how: ['Tap a switch to turn it. Send every train to the station with its colour and sign.', 'Three trains at the wrong station and the day is over.'],
      trains: 'Trains',
      wrong: 'Mistakes',
      left: 'left',
      right: 'right',
      sw: 'Switch',
      won: 'All trains are home',
      lost: 'Too many lost trains',
    },
    vi: {
      title: 'Người Gác Ghi Tàu',
      how: ['Chạm vào ghi để bẻ. Đưa mỗi tàu về đúng ga cùng màu và cùng dấu hiệu.', 'Ba tàu vào nhầm ga là thua.'],
      trains: 'Tàu',
      wrong: 'Nhầm',
      left: 'trái',
      right: 'phải',
      sw: 'Ghi',
      won: 'Mọi tàu đã về ga',
      lost: 'Quá nhiều tàu đi lạc',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(ctx.level, rng)
    let at = -1
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [t.trains, `${s.home}/${s.total}`], [t.wrong, `${s.wrong}/${MISTAKES}`])
    hud()
    const flip = (i: number) => {
      toggle(s, i)
      sfx.tone(s.switches[i]!.side ? 520 : 420, 60, { type: 'square', vol: 0.18 })
      ctx.say(`${t.sw} ${i + 1}: ${s.switches[i]!.side ? t.right : t.left}`)
    }
    const spot = (state: State, to: number) => (to >= 0 ? state.switches[to]! : state.stations[-1 - to]!)
    const track = (p: Pen, x1: number, y1: number, x2: number, y2: number) => {
      const long = Math.hypot(x2 - x1, y2 - y1)
      const nx = -(y2 - y1) / long
      const ny = (x2 - x1) / long
      p.line([x1, y1, x2, y2], '#c9b48c', 26)
      for (let d = 5; d < long; d += 11) {
        const x = x1 + ((x2 - x1) * d) / long
        const y = y1 + ((y2 - y1) * d) / long
        p.line([x - nx * 11, y - ny * 11, x + nx * 11, y + ny * 11], '#7b5a3c', 4)
      }
      for (const k of [-6, 6]) p.line([x1 + nx * k, y1 + ny * k, x2 + nx * k, y2 + ny * k], '#5b6472', 3)
    }
    return {
      state: s,
      live: true,
      tap(x, y) {
        at = -1
        const near = s.switches.map((sw, i) => ({ i, d: Math.hypot(sw.x - x, sw.y - y) })).sort((a, b) => a.d - b.d)[0]
        if (near && near.d < 56) flip(near.i)
      },
      key(key) {
        const n = s.switches.length
        if (key === 'left' || key === 'up') at = at < 0 ? 0 : (at + n - 1) % n
        else if (key === 'right' || key === 'down') at = (at + 1) % n
        else if (key === 'ok') {
          if (at < 0) at = 0
          else flip(at)
        } else if (Number(key) >= 1 && Number(key) <= n) {
          at = Number(key) - 1
          flip(at)
        } else return false
        return true
      },
      update(dt) {
        for (const e of step(s, dt, rng)) {
          if (e.kind === 'depart') sfx.tone(300, 120, { type: 'sine', vol: 0.12 })
          else if (e.kind === 'home') {
            const st = s.stations[e.station]!
            sfx.good(s.home % 9)
            fx.burst(st.x, st.y - 14, HUES[st.hue]!.light, 14, 130)
          } else if (e.kind === 'wrong') {
            const st = s.stations[e.station]!
            sfx.bad()
            fx.shake(6)
            fx.note('✕', st.x, st.y - 40, '#ffffff', 34)
            ctx.say(`${t.wrong} ${s.wrong}/${MISTAKES}`)
          } else if (e.kind === 'won') ctx.end({ won: true, title: t.won, next: true, score: s.home, lines: [`${t.trains} ${s.home}/${s.total}`] })
          else ctx.end({ won: false, title: t.lost, lines: [`${t.trains} ${s.home}/${s.total}`] })
          hud()
        }
      },
      draw(p) {
        p.still('land', (q) => {
          q.rect(0, 0, W, H, '#86b36a')
          const r = new Rng(ctx.level * 3 + 1)
          for (let i = 0; i < 7; i++) q.oval(r.range(0, W), r.range(60, 520), r.range(40, 80), r.range(18, 34), '#92bf76')
          track(q, TUNNEL.x, TUNNEL.y, s.switches[0]!.x, s.switches[0]!.y)
          for (const sw of s.switches) for (const to of sw.ways) track(q, sw.x, sw.y, spot(s, to).x, spot(s, to).y)
          for (let i = 0; i < 26; i++) {
            const x = r.range(12, W - 12)
            const y = r.range(70, 520)
            // Trees stand only where no track runs.
            const near = [...s.switches.flatMap((sw) => sw.ways.map((to) => [sw, spot(s, to)] as const)), [TUNNEL, s.switches[0]!] as const].some(([a, b]) => {
              const k = Math.max(0, Math.min(1, ((x - a.x) * (b.x - a.x) + (y - a.y) * (b.y - a.y)) / ((b.x - a.x) ** 2 + (b.y - a.y) ** 2)))
              return Math.hypot(x - a.x - (b.x - a.x) * k, y - a.y - (b.y - a.y) * k) < 36
            })
            if (near) continue
            q.oval(x + 3, y + 11, 13, 5, 'rgb(0 0 0 / 0.15)')
            q.circle(x, y, 13, '#4f8a4a')
            q.circle(x - 3, y - 4, 8, '#69a55e')
          }
          q.poly([110, 40, 128, 4, 232, 4, 250, 40], '#7d8794')
          q.rect(100, 0, 160, 16, '#6fa055')
          q.shape('#272d38', (c) => {
            c.moveTo(158, 42)
            c.lineTo(158, 24)
            c.arc(180, 24, 22, Math.PI, 0)
            c.lineTo(202, 42)
          })
        })
        for (const [i, sw] of s.switches.entries()) {
          const to = spot(s, sw.ways[sw.side])
          const long = Math.hypot(to.x - sw.x, to.y - sw.y)
          const ux = (to.x - sw.x) / long
          const uy = (to.y - sw.y) / long
          p.line([sw.x, sw.y, sw.x + ux * 40, sw.y + uy * 40], '#ffffff', 9)
          p.poly([sw.x + ux * 56, sw.y + uy * 56, sw.x + ux * 38 - uy * 13, sw.y + uy * 38 + ux * 13, sw.x + ux * 38 + uy * 13, sw.y + uy * 38 - ux * 13], '#ffffff')
          p.circle(sw.x, sw.y, 19, '#233043')
          p.circle(sw.x, sw.y, 15.5, '#ffffff')
          p.text(i + 1, sw.x, sw.y + 0.5, 17, '#233043', { weight: 800 })
          if (i === at) p.ring(sw.x, sw.y, 25, '#0b0f17', 4)
        }
        for (const train of s.trains) {
          const { x, y, turn } = where(s, train)
          const hue = HUES[train.hue]!
          p.at(x, y, () => {
            p.rect(-22, -12, 44, 26, 'rgb(0 0 0 / 0.22)', 8)
            p.rect(-23, -14, 44, 27, hue.edge, 8)
            p.rect(-23, -14, 44, 24, hue.face, 8)
            p.rect(12, -10, 7, 16, '#dff2ff', 3)
          }, turn)
          p.circle(x, y - 1, 9.5, '#ffffff')
          p.mark(train.hue, x, y - 1, 5.8, hue.edge)
        }
        for (const st of s.stations) {
          const hue = HUES[st.hue]!
          const w = Math.min(84, W / s.stations.length - 8)
          p.rect(st.x - w / 2, st.y - 14, w, 60, hue.edge, 10)
          p.rect(st.x - w / 2, st.y - 14, w, 54, hue.face, 10)
          p.poly([st.x - w / 2 - 4, st.y - 10, st.x, st.y - 32, st.x + w / 2 + 4, st.y - 10], hue.edge)
          p.circle(st.x, st.y + 13, 17, '#ffffff')
          p.mark(st.hue, st.x, st.y + 13, 10.5, hue.edge)
        }
        // The next trains, so there is time to plan.
        s.due.slice(0, 4).forEach((hue, i) => {
          const x = 330 - i * 26
          p.circle(x, 22, 12, HUES[hue]!.face)
          p.mark(hue, x, 22, 6.5, '#ffffff')
        })
      },
    }
  },
})
