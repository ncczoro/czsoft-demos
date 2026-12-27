import { Buttons, Cursor, define, Grid, H, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { build, call, canBuild, COLS, LIGHTS, place, range, refund, ROWS, sell, start, step, TOP, upgrade, upgradeCost, WAVES, type Foe, type Light } from './rules.ts'

const SIZE = 49
const grid = new Grid(COLS, ROWS, (W - COLS * SIZE) / 2, 22, SIZE)
const BAR = 526
const GLOW: Record<Light, string> = { candle: '#ffc65c', beam: '#ff9ad5', frost: '#8fdcff' }
const KEYS: Light[] = ['candle', 'beam', 'frost']

export default define({
  id: 'lantern-line',
  bg: '#1b2b2a',
  levels: true,
  text: {
    en: {
      title: 'Lantern Line',
      how: ['Tap a free square and place a lantern. Its light wears the shadows down.', 'Tap a lantern to make it stronger or to sell it. Keep the village safe for ten waves.'],
      wave: 'Wave',
      coins: 'Coins',
      call: 'Next wave',
      pick: 'Tap a free square to build',
      busy: 'The shadows are coming',
      better: 'Upgrade',
      sell: 'Sell',
      full: 'Best',
      names: { candle: 'Candle', beam: 'Beam', frost: 'Frost' },
      does: { candle: 'quick, near', beam: 'strong, far', frost: 'slows all' },
      done: 'Wave done',
      won: 'The village sleeps well',
      lost: 'The lights went out',
    },
    vi: {
      title: 'Hàng Đèn Giữ Làng',
      how: ['Chạm vào ô trống để đặt đèn. Ánh sáng làm bóng tối yếu dần.', 'Chạm vào đèn để nâng cấp hoặc bán. Giữ làng an toàn qua mười đợt.'],
      wave: 'Đợt',
      coins: 'Xu',
      call: 'Đợt tiếp theo',
      pick: 'Chạm vào ô trống để đặt đèn',
      busy: 'Bóng tối đang đến',
      better: 'Nâng cấp',
      sell: 'Bán',
      full: 'Cao nhất',
      names: { candle: 'Đèn cầy', beam: 'Đèn pha', frost: 'Đèn băng' },
      does: { candle: 'nhanh, gần', beam: 'mạnh, xa', frost: 'làm chậm' },
      done: 'Xong một đợt',
      won: 'Cả làng ngủ ngon',
      lost: 'Đèn đã tắt',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(ctx.level)
    const cursor = new Cursor(COLS, ROWS, 3, 2)
    let picked = -1
    let time = 0
    let shown = ''
    const hud = () => {
      const now = `${s.wave}|${s.coins}|${s.lives}`
      if (now === shown) return
      shown = now
      ctx.hud([word(lang, 'level'), ctx.level], [t.wave, `${s.wave}/${WAVES}`], [t.coins, s.coins], [word(lang, 'lives'), s.lives])
    }
    hud()
    const go = () => {
      call(s, rng)
      picked = -1
      sfx.tone(240, 300, { type: 'triangle', vol: 0.4, slide: 160 })
      ctx.say(`${t.wave} ${s.wave}`)
    }
    const put = (kind: Light) => {
      if (picked < 0 || !build(s, picked, kind)) return sfx.bad()
      sfx.good(3)
      fx.burst(grid.cx(picked), grid.cy(picked), GLOW[kind], 12, 120)
      ctx.say(t.names[kind])
      hud()
    }
    const better = () => {
      if (!upgrade(s, picked)) return sfx.bad()
      sfx.good(6)
      fx.burst(grid.cx(picked), grid.cy(picked), '#ffffff', 14, 130)
      hud()
    }
    const away = () => {
      if (!sell(s, picked)) return
      sfx.drop()
      picked = -1
      hud()
    }
    const start_ = new Buttons().add(t.call, 90, BAR + 40, 180, go, { key: 'n' })
    const choose = (cell: number) => {
      picked = cell === picked || !(canBuild(s, cell) || s.lamps.has(cell)) ? -1 : cell
      if (picked >= 0) sfx.tap()
    }
    // Three cards to build with, or two for a lantern that is there already.
    const cards = (): { kind?: Light; label: string; note: string; cost: number; off: boolean; act: () => void }[] => {
      const lamp = s.lamps.get(picked)
      if (lamp) return [
        { kind: lamp.kind, label: t.better, note: lamp.level >= TOP ? t.full : `${lamp.level} → ${lamp.level + 1}`, cost: lamp.level >= TOP ? 0 : upgradeCost(lamp), off: lamp.level >= TOP || s.coins < upgradeCost(lamp), act: better },
        { label: t.sell, note: t.names[lamp.kind], cost: -refund(lamp), off: false, act: away },
      ]
      return KEYS.map((kind) => ({ kind, label: t.names[kind], note: t.does[kind], cost: LIGHTS[kind].cost, off: s.coins < LIGHTS[kind].cost, act: () => put(kind) }))
    }
    const cardBox = (i: number, of: number) => {
      const w = (W - 16 - (of - 1) * 8) / of
      return { x: 8 + i * (w + 8), w }
    }
    const lampAt = (p: Pen, kind: Light, x: number, y: number, level: number, k = 1) => p.at(x, y, () => {
      p.oval(0, 17, 13, 4, 'rgb(0 0 0 / 0.3)')
      p.rect(-3, -2, 6, 19, '#6b4a32', 2)
      if (kind === 'beam') {
        p.poly([-10, -4, 10, -4, 13, -17, -13, -17], HUES[5]!.edge)
        p.rect(-11, -21, 22, 9, HUES[5]!.light, 3)
      } else if (kind === 'frost') {
        p.poly([0, -24, 11, -13, 0, -1, -11, -13], HUES[3]!.face)
        p.poly([0, -24, 11, -13, 0, -13], HUES[3]!.light)
      } else {
        p.rect(-9, -20, 18, 19, '#7b2f28', 4)
        p.rect(-6, -17, 12, 13, '#ffd98a', 3)
        p.oval(0, -10, 2.6, 4.6, '#ffffff')
      }
      for (let i = 0; i < level; i++) p.circle((i - (level - 1) / 2) * 7, 12, 2.6, '#ffffff')
    }, 0, k)
    const shadow = (p: Pen, f: Foe) => {
      const at = place(s, f.far)
      const x = grid.x + at.x * SIZE
      const y = grid.y + at.y * SIZE
      const r = { shade: 11, runner: 9, brute: 16, giant: 22 }[f.kind]
      const bob = ctx.reduced ? 0 : Math.sin(time * 9 + f.far * 4) * 1.6
      p.oval(x, y + r, r, r * 0.3, 'rgb(0 0 0 / 0.3)')
      const color = f.slow ? '#5a7fb0' : { shade: '#43365e', runner: '#6b2f52', brute: '#2f3f52', giant: '#1d1730' }[f.kind]
      p.shape(color, (c) => {
        c.moveTo(x - r, y + r)
        c.quadraticCurveTo(x - r - 2, y - r - bob, x, y - r - bob)
        c.quadraticCurveTo(x + r + 2, y - r - bob, x + r, y + r)
        c.quadraticCurveTo(x, y + r * 0.6, x - r, y + r)
      })
      if (f.kind === 'brute' || f.kind === 'giant') for (const side of [-1, 1]) p.poly([x + side * r * 0.35, y - r * 0.7, x + side * r * 0.95, y - r * 1.35, x + side * r * 0.85, y - r * 0.4], color)
      for (const side of [-1, 1]) p.circle(x + side * r * 0.36, y - r * 0.15 - bob, r * 0.17, '#ffe98a')
      if (f.hp >= f.max) return
      p.rect(x - 13, y - r - 11, 26, 4, 'rgb(0 0 0 / 0.5)', 2)
      p.rect(x - 13, y - r - 11, 26 * Math.max(0, f.hp / f.max), 4, '#ff8f8f', 2)
    }
    return {
      state: s,
      live: true,
      tap(x, y) {
        cursor.hide()
        if (y > BAR) {
          if (picked >= 0) {
            const list = cards()
            const i = list.findIndex((_, n) => x >= cardBox(n, list.length).x && x <= cardBox(n, list.length).x + cardBox(n, list.length).w)
            list[i]?.act()
          } else if (!s.running) start_.tap(x, y)
          return
        }
        choose(grid.at(x, y))
      },
      key(key) {
        if (cursor.key(key)) return true
        if (key === 'ok' && cursor.shown) return choose(cursor.y * COLS + cursor.x), true
        if (key === 'back' && picked >= 0) return (picked = -1), true
        if (picked >= 0 && key >= '1' && key <= '3') return cards()[Number(key) - 1]?.act(), true
        return !s.running && start_.key(key)
      },
      update(dt) {
        time += dt
        for (const e of step(s, dt)) {
          if (e.kind === 'flash') sfx.tone(e.light === 'beam' ? 520 : e.light === 'frost' ? 900 : 700, 50, { type: 'triangle', vol: e.light === 'beam' ? 0.18 : 0.06, slide: 300 })
          else if (e.kind === 'beaten') {
            sfx.tone(240, 90, { type: 'square', vol: 0.1, slide: 110 })
            fx.burst(grid.x + e.x * SIZE, grid.y + e.y * SIZE, '#ffe6a8', 8, 110)
          } else if (e.kind === 'through') {
            sfx.bad()
            fx.shake(7)
            ctx.say(`${word(lang, 'lives')} ${s.lives}`)
          } else if (e.kind === 'wave') {
            sfx.good(7)
            fx.note(t.done, W / 2, 250, '#ffffff', 26)
            ctx.say(`${t.done}. ${t.coins} ${s.coins}`)
          } else if (e.kind === 'won') ctx.end({ won: true, title: t.won, next: true, score: s.lives, lines: [`${word(lang, 'lives')} ${s.lives}/10`], delay: 1200 })
          else ctx.end({ won: false, title: t.lost, lines: [`${t.wave} ${s.wave}/${WAVES}`] })
        }
        hud()
      },
      draw(p) {
        p.still(`map${ctx.level}`, (q) => {
          q.rect(0, 0, W, H, '#1b2b2a')
          q.rect(grid.x - 4, grid.y - 4, COLS * SIZE + 8, ROWS * SIZE + 8, '#2f4f41', 12)
          const r = new Rng(ctx.level * 5)
          for (let cell = 0; cell < COLS * ROWS; cell++) {
            if (s.path.includes(cell)) continue
            const x = grid.left(cell)
            const y = grid.top(cell)
            q.rect(x + 2, y + 2, SIZE - 4, SIZE - 4, (cell + Math.floor(cell / COLS)) % 2 ? '#3a604d' : '#3f6753', 8)
            for (let i = 0; i < 2; i++) {
              const gx = x + r.range(10, SIZE - 10)
              const gy = y + r.range(12, SIZE - 8)
              q.line([gx - 3, gy - 5, gx, gy, gx + 3, gy - 5], '#54826a', 1.6)
            }
          }
          const points = s.path.flatMap((cell) => [grid.cx(cell), grid.cy(cell)])
          q.line(points, '#5d4a3a', SIZE - 8)
          q.line(points, '#8a7156', SIZE - 15)
          for (let i = 0; i < points.length; i += 2) for (let k = 0; k < 2; k++) q.oval(points[i]! + r.range(-12, 12), points[i + 1]! + r.range(-12, 12), 4, 2.6, '#a48a6c')
          // The village at the end of the way.
          const home = s.path.at(-1)!
          const x = grid.cx(home)
          const y = grid.cy(home)
          for (const [dx, dy, k] of [[-13, -4, 0.8], [12, -2, 0.85], [0, 7, 1]] as const) {
            q.rect(x + dx - 11 * k, y + dy - 4 * k, 22 * k, 15 * k, '#f1dcb8', 2)
            q.poly([x + dx - 14 * k, y + dy - 3 * k, x + dx, y + dy - 16 * k, x + dx + 14 * k, y + dy - 3 * k], '#c4523f')
            q.rect(x + dx - 3 * k, y + dy + 2 * k, 6 * k, 9 * k, '#ffcf70', 1)
          }
        })
        for (const [cell, lamp] of s.lamps) p.fade(0.32, () => p.glow(grid.cx(cell), grid.cy(cell) - 8, SIZE * 0.95, GLOW[lamp.kind]))
        if (picked >= 0) {
          const lamp = s.lamps.get(picked)
          p.frame(grid.left(picked) + 2, grid.top(picked) + 2, SIZE - 4, SIZE - 4, '#ffffff', 3, 8)
          if (lamp) p.clip(grid.x - 4, grid.y - 4, COLS * SIZE + 8, ROWS * SIZE + 8, 12, () => p.fade(0.16, () => p.circle(grid.cx(picked), grid.cy(picked), range(lamp) * SIZE, '#ffffff')))
        }
        for (const f of s.foes) shadow(p, f)
        for (const [cell, lamp] of s.lamps) {
          const x = grid.cx(cell)
          const y = grid.cy(cell)
          if (lamp.flash) p.fade(lamp.flash * 5, () => {
            if (lamp.kind === 'frost') p.ring(x, y, range(lamp) * SIZE * (1 - lamp.flash * 3), GLOW.frost, 5)
            else p.line([x, y - 10, grid.x + lamp.aim.x * SIZE, grid.y + lamp.aim.y * SIZE], GLOW[lamp.kind], lamp.kind === 'beam' ? 7 : 3)
          })
          lampAt(p, lamp.kind, x, y, lamp.level)
        }
        cursor.draw(p, grid.x + cursor.x * SIZE + 2, grid.y + cursor.y * SIZE + 2, SIZE - 4, SIZE - 4)
        if (picked >= 0) {
          const list = cards()
          list.forEach((card, i) => {
            const { x, w } = cardBox(i, list.length)
            p.fade(card.off ? 0.45 : 1, () => {
              p.rect(x, BAR + 4, w, 100, '#28403a', 14)
              p.frame(x, BAR + 4, w, 100, card.kind ? GLOW[card.kind] : '#ffffff', 2, 14)
              if (card.kind) lampAt(p, card.kind, x + 26, BAR + 38, 1, 0.95)
              else p.disc(x + 26, BAR + 32, 11, HUES[1]!)
              p.text(card.label, x + 46, BAR + 26, 16, '#ffffff', { align: 'left', max: w - 52 })
              p.text(card.note, x + 46, BAR + 46, 12.5, '#cfe0d8', { align: 'left', weight: 500, max: w - 50 })
              if (card.cost) {
                p.circle(x + w / 2 - 19, BAR + 82, 7, '#ffd34d')
                p.text(card.cost < 0 ? `+${-card.cost}` : card.cost, x + w / 2 - 7, BAR + 82, 17, '#ffe9a8', { align: 'left' })
              }
            })
          })
        } else if (s.running) p.text(t.busy, W / 2, BAR + 54, 17, '#cfe0d8', { weight: 600 })
        else {
          p.text(t.pick, W / 2, BAR + 20, 16, '#cfe0d8', { weight: 600 })
          start_.draw(p)
        }
      },
    }
  },
})
