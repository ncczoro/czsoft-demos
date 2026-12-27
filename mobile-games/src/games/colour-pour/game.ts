import { Buttons, Cursor, define, easeInOut, H, HUES, lerp, W, word, type Pen } from '../../engine/index.ts'
import { flow, make, pour, SIZE, solve, solved, type Tubes } from './rules.ts'

const TUBE = 46
const UNIT = 33
const TALL = SIZE * UNIT + 16

export default define({
  id: 'colour-pour',
  bg: '#241a38',
  levels: true,
  text: {
    en: {
      title: 'Colour Pour',
      how: ['Tap a tube, then the tube to pour into.', 'Sort the drinks: one colour per tube.'],
      par: 'Par',
      tube: 'Tube',
      empty: 'empty',
      names: ['red', 'amber', 'green', 'blue', 'violet', 'pink', 'teal', 'sand'],
    },
    vi: {
      title: 'Rót Màu',
      how: ['Chạm một ống, rồi chạm ống muốn rót vào.', 'Phân loại nước: mỗi ống một màu.'],
      par: 'Chuẩn',
      tube: 'Ống',
      empty: 'trống',
      names: ['đỏ', 'cam', 'lục', 'lam', 'tím', 'hồng', 'ngọc', 'cát'],
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    const { tubes, par } = make(ctx.level)
    const s = { tubes, moves: 0 }
    const history: Tubes[] = []
    let picked = -1
    let tip: [number, number] | null = null
    /** The pour on screen: how far the tube has travelled and how much has run out. */
    let act: { a: number; b: number; colour: number; n: number; go: number; run: number } | null = null

    const rows = tubes.length > 5 ? 2 : 1
    const first = rows === 1 ? tubes.length : Math.ceil(tubes.length / 2)
    const cursor = new Cursor(first, rows)
    const place = (i: number): [number, number] => {
      const row = i < first ? 0 : 1
      const count = row ? tubes.length - first : first
      const gap = W / count
      return [gap * ((row ? i - first : i) + 0.5), rows === 1 ? 210 : 122 + row * 222]
    }
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [word(lang, 'moves'), s.moves], [t.par, par])
    hud()

    const describe = (i: number) => {
      const tube = s.tubes[i]!
      return `${t.tube} ${i + 1}: ${tube.length ? [...tube].reverse().map((c) => t.names[c]).join(', ') : t.empty}`
    }

    const choose = (i: number) => {
      if (act || i < 0 || i >= tubes.length) return
      tip = null
      if (picked < 0) {
        if (!s.tubes[i]!.length) return
        picked = i
        sfx.pick()
        return
      }
      const a = picked
      picked = -1
      if (a === i) return sfx.tap()
      const n = flow(s.tubes, a, i)
      if (!n) {
        sfx.bad()
        if (s.tubes[i]!.length) picked = i
        return
      }
      history.push(s.tubes.map((tube) => [...tube]))
      const now = (act = { a, b: i, colour: s.tubes[a]!.at(-1)!, n, go: 0, run: 0 })
      s.moves++
      hud()
      fx.tween(190, (k) => (now.go = easeInOut(k)), () => {
        for (let k = 0; k < n; k++) sfx.tone(300 + s.tubes[i]!.length * 60 + k * 60, 90, { type: 'sine', vol: 0.4, at: sfx.now + k * 0.09 })
        fx.tween(130 + n * 80, (k) => (now.run = k), () => {
          pour(s.tubes, a, i)
          now.run = 0
          now.n = 0
          const target = s.tubes[i]!
          if (target.length === SIZE && target.every((c) => c === target[0])) {
            const [x, y] = place(i)
            sfx.good(4)
            fx.burst(x, y, HUES[target[0]!]!.light, 16)
          }
          ctx.say(describe(i))
          fx.tween(170, (k) => (now.go = 1 - easeInOut(k)), () => {
            act = null
            if (solved(s.tubes)) ctx.end({ won: true, next: true, title: word(lang, 'solved'), lines: [`${word(lang, 'moves')} ${s.moves} · ${t.par} ${par}`] })
          })
        })
      })
    }

    const buttons = new Buttons()
      .add(word(lang, 'undo'), 60, 570, 112, () => {
        if (act) return
        s.tubes = history.pop()!
        s.moves++
        picked = -1
        tip = null
        hud()
        sfx.tap()
      }, { key: 'back', off: () => !history.length })
      .add(word(lang, 'hint'), 188, 570, 112, () => {
        if (act) return
        // No way on from here: point back to the last position that can still be solved.
        tip = solve(s.tubes, 12_000)?.[0] ?? null
        picked = -1
        if (tip) {
          sfx.pick()
          ctx.say(`${t.tube} ${tip[0] + 1} → ${tip[1] + 1}`)
        } else sfx.bad()
      }, { key: 'h' })

    /** Liquid and glass. `out` units leave from the top and `into` units arrive. */
    const drawTube = (p: Pen, i: number, out = 0, into = 0, colour = 0) => {
      const tube = s.tubes[i]!
      p.clip(-TUBE / 2 + 3, -TALL / 2, TUBE - 6, TALL - 3, 18, () => {
        p.rect(-TUBE / 2, -TALL / 2, TUBE, TALL, 'rgb(255 255 255 / 0.07)')
        let y = TALL / 2 - 3
        const units: [number, number][] = tube.map((c) => [c, 1])
        let less = out
        for (let k = units.length - 1; k >= 0 && less > 0; k--) {
          const cut = Math.min(1, less)
          units[k] = [units[k]![0], 1 - cut]
          less -= cut
        }
        if (into) units.push([colour, into])
        units.forEach(([c, size], k) => {
          const h = HUES[c]!
          const tall = UNIT * size
          y -= tall
          p.rect(-TUBE / 2, y, TUBE, tall + 1, h.face)
          p.rect(-TUBE / 2, y, 9, tall + 1, h.edge)
          if (k === units.length - 1 && size > 0.05) p.rect(-TUBE / 2, y, TUBE, 4, h.light)
          if (size > 0.8) p.mark(c, 3, y + tall / 2 + 1, 6.5, h.light)
        })
      })
      p.frame(-TUBE / 2, -TALL / 2, TUBE, TALL, 'rgb(255 255 255 / 0.5)', 2.5, 20)
      p.rect(-TUBE / 2 - 4, -TALL / 2 - 4, TUBE + 8, 9, '#d9d2ea', 4.5)
    }

    return {
      state: s,
      tap(x, y) {
        cursor.hide()
        if (buttons.tap(x, y)) return
        for (let i = 0; i < tubes.length; i++) {
          const [cx, cy] = place(i)
          if (Math.abs(x - cx) < 34 && Math.abs(y - cy) < TALL / 2 + 18) return choose(i)
        }
      },
      key(key) {
        if (cursor.key(key)) {
          const i = Math.min(cursor.y * first + cursor.x, tubes.length - 1)
          ctx.say(describe(i))
          return true
        }
        if (key === 'ok') return choose(Math.min(cursor.y * first + cursor.x, tubes.length - 1)), true
        return buttons.key(key)
      },
      draw(p) {
        p.still('bar', (q) => {
          q.sky('#3a2856', '#241a38')
          // Wall panels, and two shelves.
          for (let x = 0; x < W; x += 45) q.rect(x, 0, 22, H, 'rgb(255 255 255 / 0.025)')
          for (let row = 0; row < rows; row++) {
            const y = (rows === 1 ? 210 : 122 + row * 222) + TALL / 2
            q.rect(8, y + 1, 344, 12, '#1a1229', 6)
            q.rect(8, y - 2, 344, 10, '#7a5a8c', 5)
          }
        })
        s.tubes.forEach((_, i) => {
          if (act?.a === i) return
          const [x, y] = place(i)
          const up = picked === i ? -18 : tip?.[0] === i ? -8 : 0
          p.at(x, y + up, () => drawTube(p, i, 0, act?.b === i ? act.run * act.n : 0, act?.colour))
          if (tip?.includes(i)) p.poly(tip[0] === i ? [x - 8, y - 112, x + 8, y - 112, x, y - 124] : [x - 8, y - 104, x + 8, y - 104, x, y - 92], '#ffffff')
          cursor.y * first + cursor.x === i && cursor.draw(p, x - 27, y - TALL / 2 - 8, 54, TALL + 12, 20)
        })
        if (act) {
          const [ax, ay] = place(act.a)
          const [bx, by] = place(act.b)
          const side = bx > W / 2 ? -1 : 1
          const turn = -side * act.go * (1.12 + act.run * 0.25)
          const x = lerp(ax, bx + side * 62, act.go)
          const y = lerp(ay - 18, by - TALL / 2 - 42, act.go)
          if (act.run > 0) {
            const h = HUES[act.colour]!
            const top = by + TALL / 2 - 3 - (s.tubes[act.b]!.length + act.run * act.n) * UNIT
            p.rect(bx - 3, by - TALL / 2 - 34, 6, top - (by - TALL / 2 - 34), h.face, 3)
          }
          p.at(x, y, () => drawTube(p, act!.a, act!.run * act!.n), turn)
        }
        buttons.draw(p)
      },
    }
  },
})
