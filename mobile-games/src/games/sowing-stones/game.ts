import { Cursor, define, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { duel } from '../../shared/duel.ts'
import { rules, sow, start, type State } from './rules.ts'

const HOUSE = { w: 52, h: 96 }
/** Side 0 sits at the bottom, from left to right; side 1 at the top, from right to left: sowing runs round the board. */
const houseX = (i: number) => 34 + (i < 6 ? i : 11 - i) * 58.4
const houseY = (i: number) => (i < 6 ? 378 : 262)
const STORE = [
  { x: 180, y: 512 },
  { x: 180, y: 128 },
] as const
const SEED = ['#6d8f5a', '#8aa36b', '#587a4d', '#9bb07c']

export default define({
  id: 'sowing-stones',
  bg: '#e3cfa8',
  text: {
    en: {
      title: 'Sowing Stones',
      how: ['Tap one of your houses, in the bottom row. Its seeds are sown one by one round the board.', 'End on a house over there with two or three seeds and you take them. Most seeds win.'],
      options: ['Easy', 'Hard', 'Two players'],
      south: 'Bottom',
      north: 'Top',
      house: 'House',
      took: 'takes',
      feed: 'You must give the other side seeds',
    },
    vi: {
      title: 'Gieo Hạt Oware',
      how: ['Chạm vào một ô của bạn ở hàng dưới. Hạt sẽ được rải từng viên vòng quanh bàn.', 'Hạt cuối rơi vào ô bên kia có hai hoặc ba hạt thì bạn ăn. Ai nhiều hạt hơn sẽ thắng.'],
      options: ['Dễ', 'Khó', 'Hai người'],
      south: 'Dưới',
      north: 'Trên',
      house: 'Ô',
      took: 'ăn',
      feed: 'Bạn phải gieo sang cho bên kia',
    },
  },
  make(ctx) {
    const { fx, sfx, t, lang } = ctx
    // What is on screen: it follows the sowing seed by seed.
    let view: Pick<State, 'houses' | 'store'> = structuredClone(start())
    let lit = -1
    const cursor = new Cursor(6, 2, 0, 1)
    const hud = () => ctx.hud([d.name(0), view.store[0]], [d.name(1), view.store[1]])
    const d = duel(ctx, rules, start(), {
      names: [t.south, t.north],
      budget: [60, 9000],
      slip: 0.25,
      describe: (house) => `${t.house} ${(house % 6) + 1}`,
      moved(house, before, after) {
        const { path, taken } = sow(before, house)
        const side = before.turn
        const beat = Math.max(55, Math.min(150, 1300 / path.length))
        lit = house
        view.houses[house] = 0
        sfx.pick()
        path.forEach((at, i) => ctx.after((i + 1) * beat, () => {
          view.houses[at]!++
          sfx.tone(480 + at * 22, 45, { type: 'sine', vol: 0.3 })
          ctx.wake()
        }))
        const sown = (path.length + 1) * beat + 120
        taken.forEach((at, i) => ctx.after(sown + i * 190, () => {
          view.store[side] += view.houses[at]!
          fx.burst(houseX(at), houseY(at), '#fff1b8', 12, 130)
          fx.note(`+${view.houses[at]}`, houseX(at), houseY(at) - 20, '#5a2f12', 26)
          view.houses[at] = 0
          sfx.good(4 + i)
          hud()
        }))
        const all = sown + taken.length * 190
        ctx.after(all, () => {
          view = { houses: [...after.houses], store: [...after.store] }
          if (taken.length) ctx.say(`${d.name(side)} ${t.took} ${after.store[side] - before.store[side]}. ${after.store[0]} : ${after.store[1]}`)
          hud()
        })
        return all + 40
      },
    })
    hud()
    const go = (house: number) => {
      if (!d.open || Math.floor(house / 6) !== d.s.turn) return
      if (rules.moves(d.s).includes(house)) return d.play(house)
      sfx.bad()
      if (d.s.houses[house]) {
        fx.note(t.feed, W / 2, 200, '#8a2f1c', 17)
        ctx.say(t.feed)
      }
    }
    const pile = (p: Pen, n: number, x: number, y: number, wide: number, high: number, seed: number) => {
      const r = new Rng(seed)
      const turn = r.range(0, 6)
      for (let i = 0; i < n; i++) {
        // A sunflower's pattern fills any number evenly.
        const a = turn + i * 2.4
        const far = Math.sqrt((i + 0.5) / Math.max(n, 7))
        const sx = x + Math.cos(a) * far * wide
        const sy = y + Math.sin(a) * far * high
        p.circle(sx + 1, sy + 1.6, 6.4, 'rgb(40 20 8 / 0.35)')
        p.circle(sx, sy, 6.2, SEED[(i * 7 + seed) % 4]!)
        p.circle(sx - 1.8, sy - 2, 1.8, 'rgb(255 255 255 / 0.55)')
      }
    }
    return {
      state: d,
      tap(x, y) {
        cursor.hide()
        for (let i = 0; i < 12; i++) if (Math.abs(x - houseX(i)) < 29 && Math.abs(y - houseY(i)) < 58) go(i)
      },
      key(key) {
        if (cursor.key(key)) return true
        if (key === 'ok' && cursor.shown) return go(cursor.y ? cursor.x : 11 - cursor.x), true
        return key >= '1' && key <= '6' ? (go(Number(key) - 1 + d.s.turn * 6), true) : false
      },
      draw(p) {
        p.still('board', (q) => {
          q.sky('#eedcb8', '#e3cfa8', '#d4bb8c')
          const r = new Rng(6)
          for (let i = 0; i < 26; i++) q.line([0, i * 26 + r.range(-6, 6), W, i * 26 + r.range(-6, 6)], 'rgb(120 80 30 / 0.06)', r.range(2, 7))
          for (const s of STORE) {
            q.oval(s.x, s.y + 7, 132, 46, 'rgb(60 30 10 / 0.25)')
            q.oval(s.x, s.y, 132, 46, '#8c5a30')
            q.oval(s.x, s.y + 3, 120, 37, '#6a4020')
          }
          q.rect(4, 208, W - 8, 232, 'rgb(60 30 10 / 0.28)', 40)
          q.rect(4, 200, W - 8, 232, '#8c5a30', 40)
          q.rect(4, 200, W - 8, 226, '#a56d3c', 40)
          for (let i = 0; i < 7; i++) q.line([24, 214 + i * 33, W - 24, 216 + i * 33], 'rgb(60 30 10 / 0.1)', 3)
          for (let i = 0; i < 12; i++) {
            q.rect(houseX(i) - HOUSE.w / 2, houseY(i) - HOUSE.h / 2, HOUSE.w, HOUSE.h, '#6a4020', 26)
            q.rect(houseX(i) - HOUSE.w / 2 + 2, houseY(i) - HOUSE.h / 2 + 5, HOUSE.w - 4, HOUSE.h - 7, '#7b4c28', 24)
          }
        })
        const moves = d.open ? rules.moves(d.s) : []
        for (let i = 0; i < 12; i++) {
          const x = houseX(i)
          const y = houseY(i)
          if (moves.includes(i)) p.frame(x - HOUSE.w / 2 - 1, y - HOUSE.h / 2 - 1, HOUSE.w + 2, HOUSE.h + 2, HUES[1]!.light, 3, 27)
          else if (i === lit) p.frame(x - HOUSE.w / 2 - 1, y - HOUSE.h / 2 - 1, HOUSE.w + 2, HOUSE.h + 2, 'rgb(255 255 255 / 0.35)', 2.5, 27)
          pile(p, view.houses[i]!, x, y, 15, 33, i + 3)
          const ty = i < 6 ? y + 62 : y - 61
          p.circle(x, ty, 12, '#fff6e0')
          p.text(view.houses[i]!, x, ty + 0.5, 14, '#5a2f12')
        }
        for (const side of [0, 1] as const) {
          const s = STORE[side]
          pile(p, view.store[side], s.x - 20, s.y + 2, 84, 24, 40 + side)
          p.circle(s.x + 104, s.y, 20, '#fff6e0')
          p.text(view.store[side], s.x + 104, s.y + 1, 20, '#5a2f12')
          const active = d.s.turn === side && rules.winner(d.s) === null
          p.text(active && d.name(side) === word(lang, 'you') ? word(lang, 'turn') : d.name(side), s.x, side ? 64 : 578, 17, active ? '#5a2f12' : '#9a7a52', { weight: active ? 800 : 600 })
        }
        if (cursor.shown) {
          const i = cursor.y ? cursor.x : 11 - cursor.x
          cursor.draw(p, houseX(i) - HOUSE.w / 2, houseY(i) - HOUSE.h / 2, HOUSE.w, HOUSE.h, 26)
        }
      },
    }
  },
})
