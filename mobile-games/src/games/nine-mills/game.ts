import { Carry, define, H, Rng, W, word, type Pen } from '../../engine/index.ts'
import { duel } from '../../shared/duel.ts'
import { flies, MILLS, NEXT, place, POINTS, rules, start, type Move } from './rules.ts'

const STEP = 50
const X = (i: number) => W / 2 + (place(i).x - 3) * STEP
const Y = (i: number) => 306 + (place(i).y - 3) * STEP
const LOOK = [
  { face: '#fff6e4', edge: '#c9b48c', ink: '#c08a3a' },
  { face: '#3a4256', edge: '#1c2130', ink: '#8fa3cf' },
] as const

export default define({
  id: 'nine-mills',
  bg: '#c89a62',
  text: {
    en: {
      title: 'Nine Mills',
      how: ['First place your nine pieces, then move them along the lines.', 'Three in a row is a mill: take one piece from the other side.', 'With three pieces left you may jump. With two you have lost.'],
      options: ['Easy', 'Hard', 'Two players'],
      light: 'Light',
      dark: 'Dark',
      place: 'Place a piece',
      move: 'Move a piece',
      jump: 'Jump anywhere',
      take: 'Take a piece from the other side',
      think: 'Thinking…',
      said: { place: 'places a piece', move: 'moves', take: 'takes a piece' },
    },
    vi: {
      title: 'Cờ Cối Xay',
      how: ['Đầu tiên đặt chín quân, sau đó đi quân theo các đường kẻ.', 'Ba quân thẳng hàng là một cối: được ăn một quân của bên kia.', 'Còn ba quân thì được nhảy. Còn hai quân là thua.'],
      options: ['Dễ', 'Khó', 'Hai người'],
      light: 'Trắng',
      dark: 'Đen',
      place: 'Đặt một quân',
      move: 'Đi một quân',
      jump: 'Nhảy đến bất kỳ đâu',
      take: 'Ăn một quân của bên kia',
      think: 'Đang nghĩ…',
      said: { place: 'đặt một quân', move: 'đi quân', take: 'ăn một quân' },
    },
  },
  make(ctx) {
    const { fx, sfx, t } = ctx
    let last: Move | null = null
    // The piece that is on its way.
    let slide: { to: number; x: number; y: number } | null = null
    let at = -1
    const hud = () => ctx.hud([d.name(0), d.s.hand[0] + d.s.at.filter((p) => p === 0).length], [d.name(1), d.s.hand[1] + d.s.at.filter((p) => p === 1).length])
    const d = duel(ctx, rules, start(), {
      names: [t.light, t.dark],
      budget: [40, 6000],
      slip: 0.3,
      describe: (m) => ('take' in m ? t.said.take : m.from < 0 ? t.said.place : t.said.move),
      moved(move, before, after) {
        last = move
        hud()
        if ('take' in move) {
          sfx.hit()
          fx.burst(X(move.take), Y(move.take), LOOK[before.turn ? 0 : 1].face, 18, 170)
          return 200
        }
        const from = move.from < 0 ? { x: before.turn ? W - 40 : 40, y: before.turn ? 90 : 540 } : { x: X(move.from), y: Y(move.from) }
        if (carry.dragging || move.from < 0) sfx.drop()
        else sfx.pick()
        slide = { to: move.to, ...from }
        fx.tween(200, (k) => {
          if (slide) slide = { to: move.to, x: from.x + (X(move.to) - from.x) * k, y: from.y + (Y(move.to) - from.y) * k }
        }, () => (slide = null))
        if (after.take) {
          sfx.good(7)
          for (const m of MILLS) if (m.includes(move.to) && m.every((p) => after.at[p] === before.turn)) for (const p of m) fx.burst(X(p), Y(p), '#fff1a8', 8, 110)
        }
        return 210
      },
    })
    hud()
    const spot = (x: number, y: number) => {
      let best = -1
      let near = 26
      for (let i = 0; i < POINTS; i++) {
        const far = Math.hypot(x - X(i), y - Y(i))
        if (far < near) {
          near = far
          best = i
        }
      }
      return best
    }
    const targets = (from: number) => rules.moves(d.s).flatMap((m) => ('take' in m || m.from !== from ? [] : [m.to]))
    const carry = new Carry({
      at: spot,
      can: (i) => d.open && !d.s.take && !d.s.hand[d.s.turn] && d.s.at[i] === d.s.turn,
      pick: () => sfx.tap(),
      drop(from, to) {
        if (!d.open || !targets(from).includes(to)) return false
        d.play({ from, to })
        return true
      },
    })
    /** Placing and taking need one tap; moving needs two. */
    const touch = (i: number) => {
      if (!d.open || i < 0) return
      if (d.s.take) {
        if (rules.moves(d.s).some((m) => 'take' in m && m.take === i)) d.play({ take: i })
        else sfx.bad()
      } else if (d.s.hand[d.s.turn]) {
        if (d.s.at[i] === -1) d.play({ from: -1, to: i })
        else sfx.bad()
      }
    }
    const single = () => d.s.take || !!d.s.hand[d.s.turn]
    const piece = (p: Pen, side: 0 | 1, x: number, y: number, r = 17) => {
      const look = LOOK[side]
      p.circle(x, y + 3.5, r, 'rgb(40 20 8 / 0.35)')
      p.circle(x, y + 1.5, r, look.edge)
      p.circle(x, y, r - 0.5, look.face)
      // A ring for one side, a cross for the other, so colour is not the only difference.
      if (side) p.line([x - r * 0.35, y, x + r * 0.35, y], look.ink, 3)
      else p.ring(x, y, r * 0.42, look.ink, 3)
      if (side) p.line([x, y - r * 0.35, x, y + r * 0.35], look.ink, 3)
    }
    return {
      state: d,
      down: (x, y) => single() || carry.down(x, y),
      move: (x, y) => single() || carry.move(x, y),
      up: (x, y, _, cancelled) => single() || carry.up(x, y, cancelled),
      tap(x, y) {
        at = -1
        if (single()) touch(spot(x, y))
        else carry.tap(x, y)
      },
      key(key) {
        const dir = { left: [-1, 0], right: [1, 0], up: [0, -1], down: [0, 1] }[key]
        if (dir) {
          if (at < 0) at = 0
          else {
            // Along the line if there is one, else the nearest point that way.
            const along = NEXT[at]!.find((n) => Math.sign(place(n).x - place(at).x) === dir[0] && Math.sign(place(n).y - place(at).y) === dir[1])
            const here = place(at)
            const other = Array.from({ length: POINTS }, (_, i) => i)
              .filter((i) => (dir[0] ? Math.sign(place(i).x - here.x) === dir[0] : Math.sign(place(i).y - here.y) === dir[1]))
              .sort((a, b) => Math.hypot(place(a).x - here.x, place(a).y - here.y) - Math.hypot(place(b).x - here.x, place(b).y - here.y))[0]
            at = along ?? other ?? at
          }
          return true
        }
        if (key !== 'ok') return false
        if (at < 0) at = 0
        else if (single()) touch(at)
        else carry.ok(at)
        return true
      },
      draw(p) {
        p.still('board', (q) => {
          q.sky('#d9ae76', '#c89a62', '#b4844c')
          q.rect(12, 132, W - 24, 350, 'rgb(60 30 10 / 0.3)', 18)
          q.rect(12, 126, W - 24, 350, '#e9c999', 18)
          const r = new Rng(12)
          for (let i = 0; i < 22; i++) q.line([20, 136 + i * 15.5, W - 20, 136 + i * 15.5 + r.range(-3, 3)], 'rgb(150 95 40 / 0.12)', r.range(1, 5))
          for (let i = 0; i < POINTS; i++) for (const n of NEXT[i]!) if (n > i) q.line([X(i), Y(i), X(n), Y(n)], '#7b4c28', 4)
          for (let i = 0; i < POINTS; i++) q.circle(X(i), Y(i), 6.5, '#7b4c28')
        })
        const s = d.s
        const list = d.open ? rules.moves(s) : []
        for (const side of [0, 1] as const) for (let i = 0; i < s.hand[side]; i++) piece(p, side, side ? W - 34 - i * 26 : 34 + i * 26, side ? 90 : 516, 12)
        s.at.forEach((side, i) => {
          if (side === -1 || slide?.to === i || (carry.dragging && carry.from === i)) return
          piece(p, side, X(i), Y(i))
          if (s.take && list.some((m) => 'take' in m && m.take === i)) p.ring(X(i), Y(i), 21, '#c8402f', 3.5)
          if (carry.from === i) p.ring(X(i), Y(i), 21, '#1f7a4c', 4)
        })
        if (carry.from >= 0) for (const to of targets(carry.from)) p.circle(X(to), Y(to), 10, 'rgb(31 122 76 / 0.75)')
        else if (single() && !s.take && d.open) for (const m of list) if (!('take' in m)) p.circle(X(m.to), Y(m.to), 9, 'rgb(31 122 76 / 0.4)')
        if (last && !('take' in last) && !slide) p.ring(X(last.to), Y(last.to), 19.5, 'rgb(255 255 255 / 0.8)', 2)
        if (slide) piece(p, s.at[slide.to] as 0 | 1, slide.x, slide.y)
        if (carry.dragging) piece(p, s.turn, carry.x, carry.y - 8, 20)
        if (at >= 0) {
          p.ring(X(at), Y(at), 24, '#0b0f17', 5)
          p.ring(X(at), Y(at), 24, '#ffffff', 2.5)
        }
        const text = !d.open && rules.winner(s) === null && s.turn && d.name(1) === word(ctx.lang, 'ai') ? t.think : s.take ? t.take : s.hand[s.turn] ? t.place : flies(s, s.turn) ? t.jump : t.move
        p.text(`${d.name(s.turn)}: ${text.toLowerCase()}`, W / 2, H - 66, 17, '#3f2410', { max: 330 })
      },
    }
  },
})
