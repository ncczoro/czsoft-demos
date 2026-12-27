import { Buttons, define, H, HUES, W, word, type Pen } from '../../engine/index.ts'
import { PICTURES } from '../../shared/pictures.ts'
import { deal, isFree, left, pairs, start, take } from './rules.ts'

const TW = 41
const TH = 55
/** How far each layer is lifted towards the upper left. */
const LIFT = 5

export default define({
  id: 'mahjong-pairs',
  bg: '#27505c',
  levels: true,
  text: {
    en: {
      title: 'Mahjong Pairs',
      how: ['Tap two tiles with the same picture to take them away.', 'A tile is free when nothing lies on it and its left or right side is open.', 'Every board can be cleared.'],
      open: 'Pairs',
      mix: 'Shuffle',
      none: 'No pair left: shuffle or undo',
      tile: 'dots',
      won: 'All cleared!',
    },
    vi: {
      title: 'Mạt Chược Tìm Cặp',
      how: ['Chạm vào hai quân cùng hình để lấy đi.', 'Quân được lấy khi không bị quân nào đè và bên trái hoặc bên phải còn trống.', 'Bàn nào cũng có thể dọn sạch.'],
      open: 'Cặp',
      mix: 'Xáo lại',
      none: 'Hết cặp: hãy xáo lại hoặc hoàn tác',
      tile: 'chấm',
      won: 'Sạch bàn!',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(ctx.level, rng)
    let picked = -1
    let shown: number[] = []
    let past: [number, number][] = []
    let mixes = 0
    let at = -1
    const wide = Math.max(...s.tiles.map((q) => q.x)) + 1
    const high = Math.max(...s.tiles.map((q) => q.y)) + 1
    const ox = (W - wide * TW) / 2 + 5
    const oy = 74 + (7 - high) * 20
    const X = (i: number) => ox + s.tiles[i]!.x * TW - s.tiles[i]!.z * LIFT
    const Y = (i: number) => oy + s.tiles[i]!.y * TH - s.tiles[i]!.z * LIFT
    const name = (face: number) => (face < PICTURES.length ? PICTURES[face]![lang] : `${face - PICTURES.length + 1} ${t.tile}`)
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [word(lang, 'left'), left(s)], [t.open, pairs(s).length])
    hud()
    const check = () => {
      hud()
      if (!left(s)) ctx.end({ won: true, title: t.won, next: true, lines: mixes ? [`${t.mix}: ${mixes}`] : [], delay: 900 })
      else if (!pairs(s).length) {
        ctx.after(300, () => fx.note(t.none, W / 2, 40, '#ffffff', 17))
        ctx.say(t.none)
        sfx.bad()
      }
    }
    const pick = (i: number) => {
      shown = []
      if (!isFree(s.tiles, i)) {
        sfx.bad()
        return
      }
      ctx.say(name(s.tiles[i]!.face))
      if (picked < 0 || picked === i) {
        picked = picked === i ? -1 : i
        sfx.pick()
        return
      }
      if (!take(s, picked, i)) {
        picked = i
        sfx.pick()
        return
      }
      past.push([picked, i])
      for (const k of [picked, i]) fx.burst(X(k) + TW / 2, Y(k) + TH / 2, '#fff1c4', 12, 150)
      sfx.good(past.length % 9)
      picked = -1
      check()
    }
    const undo = () => {
      const last = past.pop()
      if (!last) return
      for (const i of last) s.tiles[i]!.gone = false
      picked = -1
      shown = []
      sfx.tap()
      hud()
    }
    const mix = () => {
      if (!deal(s.tiles, rng)) return sfx.bad()
      mixes++
      // The faces have changed, so there is nothing to go back to.
      past = []
      picked = -1
      shown = []
      sfx.noise(200, 0.25, 1200)
      hud()
    }
    const buttons = new Buttons()
      .add(word(lang, 'undo'), 12, H - 62, 104, undo, { key: 'u', off: () => !past.length })
      .add(word(lang, 'hint'), 128, H - 62, 104, () => {
        const pair = pairs(s)[0]
        if (!pair) return sfx.bad()
        shown = pair
        sfx.tap()
        ctx.say(name(s.tiles[pair[0]]!.face))
      }, { key: 'h' })
      .add(t.mix, 244, H - 62, 104, mix, { key: 's' })
    /** Dots, for the faces that are not pictures. */
    const dots = (p: Pen, n: number) => {
      const places = [[[0, 0]], [[0, -10], [0, 10]], [[-8, -11], [0, 0], [8, 11]], [[-8, -10], [8, -10], [-8, 10], [8, 10]]][n]!
      places.forEach(([x, y], i) => {
        p.circle(x!, y!, 7, HUES[(n + i) % 4]!.edge)
        p.circle(x!, y!, 5, HUES[(n + i) % 4]!.light)
        p.circle(x!, y!, 2.2, HUES[(n + i) % 4]!.edge)
      })
    }
    const order = s.tiles.map((_, i) => i).sort((a, b) => s.tiles[a]!.z - s.tiles[b]!.z || s.tiles[a]!.y - s.tiles[b]!.y || s.tiles[a]!.x - s.tiles[b]!.x)
    return {
      state: s,
      tap(x, y) {
        at = -1
        if (buttons.tap(x, y)) return
        for (const i of [...order].reverse()) if (!s.tiles[i]!.gone && x >= X(i) && x <= X(i) + TW && y >= Y(i) && y <= Y(i) + TH) return pick(i)
      },
      key(key) {
        const free = order.filter((i) => isFree(s.tiles, i))
        if (['left', 'right', 'up', 'down'].includes(key) && free.length) {
          if (!free.includes(at)) at = free[0]!
          else {
            // The nearest free tile in that direction.
            const [dx, dy] = { left: [-1, 0], right: [1, 0], up: [0, -1], down: [0, 1] }[key]!
            const goal = free
              .map((i) => ({ i, along: (X(i) - X(at)) * dx! + (Y(i) - Y(at)) * dy!, aside: Math.abs((X(i) - X(at)) * dy!) + Math.abs((Y(i) - Y(at)) * dx!) }))
              .filter(({ along }) => along > 6)
              .sort((a, b) => a.along + a.aside * 2 - b.along - b.aside * 2)[0]
            if (goal) at = goal.i
          }
          ctx.say(name(s.tiles[at]!.face))
          return true
        }
        if (key === 'ok' && at >= 0) return pick(at), true
        return buttons.key(key)
      },
      draw(p) {
        p.still('cloth', (q) => {
          q.rect(0, 0, W, H, '#27505c')
          q.fade(0.55, () => q.glow(W / 2, 280, 330, '#3d7a86'))
        })
        for (const i of order) {
          const q = s.tiles[i]!
          if (q.gone) continue
          const x = X(i)
          const y = Y(i)
          const free = isFree(s.tiles, i)
          p.rect(x + 4, y + 5, TW, TH, 'rgb(0 0 0 / 0.22)', 6)
          p.rect(x + 2.5, y + 3.5, TW - 1, TH - 1, '#2f8f6a', 6)
          p.rect(x + 1.2, y + 1.8, TW - 1, TH - 1, '#c9b48a', 6)
          p.rect(x, y, TW - 1, TH - 1, i === picked ? '#ffe49a' : '#fffaea', 6)
          p.frame(x, y, TW - 1, TH - 1, 'rgb(90 70 40 / 0.35)', 1, 6)
          p.at(x + TW / 2 - 0.5, y + TH / 2, () => (q.face < PICTURES.length ? PICTURES[q.face]!.draw(p) : dots(p, q.face - PICTURES.length)))
          // Tiles that cannot be taken yet are in the shade.
          if (!free) p.rect(x, y, TW - 1, TH - 1, 'rgb(20 45 55 / 0.4)', 6)
          if (i === picked) p.frame(x, y, TW - 1, TH - 1, '#d8871a', 3, 6)
          if (shown.includes(i)) p.frame(x - 1, y - 1, TW + 1, TH + 1, '#ffd34d', 4, 7)
          if (i === at) {
            p.frame(x - 2, y - 2, TW + 3, TH + 3, '#0b0f17', 5, 8)
            p.frame(x - 1, y - 1, TW + 1, TH + 1, '#ffffff', 2.5, 7)
          }
        }
        buttons.draw(p)
      },
    }
  },
})
