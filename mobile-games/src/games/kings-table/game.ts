import { Carry, Cursor, define, Grid, H, Rng, W, word, type Pen } from '../../engine/index.ts'
import { duel, type Duel } from '../../shared/duel.ts'
import { CORNERS, reach, rules, sideOf, SIZE, start, THRONE, type Move, type Piece, type State } from './rules.ts'

const CELL = 48
const grid = new Grid(SIZE, SIZE, (W - SIZE * CELL) / 2, 128, CELL)

export default define({
  id: 'kings-table',
  bg: '#5d4b3a',
  text: {
    en: {
      title: "King's Table",
      how: ['You guard the king. Bring him to any corner before the attackers catch him.', 'Pieces slide in straight lines. Stand on both sides of a piece to take it.', 'Beside his throne the king is caught only from every side.'],
      options: ['Easy', 'Hard', 'Two players'],
      king: "King's side",
      attack: 'Attackers',
      think: 'Thinking…',
      moves: 'moves',
      takes: 'takes a piece',
    },
    vi: {
      title: 'Bàn Cờ Nhà Vua',
      how: ['Bạn giữ vua. Đưa vua đến một góc bất kỳ trước khi bị vây bắt.', 'Quân đi thẳng như xe. Kẹp hai bên một quân để ăn.', 'Ở cạnh ngai vàng, vua chỉ bị bắt khi bị chặn mọi phía.'],
      options: ['Dễ', 'Khó', 'Hai người'],
      king: 'Bên giữ vua',
      attack: 'Bên vây',
      think: 'Đang nghĩ…',
      moves: 'đi quân',
      takes: 'ăn quân',
    },
  },
  make(ctx) {
    const { fx, sfx, t, lang } = ctx
    const cursor = new Cursor(SIZE, SIZE, 3, 3)
    let last: Move | null = null
    let slide: { to: number; x: number; y: number } | null = null
    const count = (piece: Piece) => d.s.at.filter((p) => p === piece).length
    const hud = () => ctx.hud([d.name(0), `${count(2)} + ♔`], [d.name(1), count(1)])
    const d: Duel<State, Move> = duel(ctx, rules, start(), {
      names: [t.king, t.attack],
      budget: [40, 5000],
      slip: 0.3,
      describe: () => t.moves,
      moved(move, before, after) {
        last = move
        hud()
        const far = Math.hypot(grid.cx(move.to) - grid.cx(move.from), grid.cy(move.to) - grid.cy(move.from))
        const ms = carry.dragging ? 60 : 120 + far * 0.9
        sfx.pick()
        slide = { to: move.to, x: grid.cx(move.from), y: grid.cy(move.from) }
        fx.tween(ms, (k) => {
          slide = { to: move.to, x: grid.cx(move.from) + (grid.cx(move.to) - grid.cx(move.from)) * k, y: grid.cy(move.from) + (grid.cy(move.to) - grid.cy(move.from)) * k }
        }, () => {
          slide = null
          sfx.drop()
        })
        const gone = before.at.flatMap((p, cell) => (p && cell !== move.from && !after.at[cell] ? [cell] : []))
        if (gone.length) ctx.after(ms, () => {
          sfx.hit()
          for (const cell of gone) fx.burst(grid.cx(cell), grid.cy(cell), before.at[cell] === 1 ? '#c8674f' : '#fff1d6', 18, 170)
          ctx.say(`${d.name(before.turn)} ${t.takes}`)
        })
        if (rules.winner(after) === 0) ctx.after(ms, () => fx.burst(grid.cx(move.to), grid.cy(move.to), '#ffd34d', 30, 220))
        return ms + (gone.length ? 180 : 20)
      },
    })
    hud()
    const carry = new Carry({
      at: (x, y) => grid.at(x, y),
      can: (cell) => d.open && sideOf(d.s.at[cell]!) === d.s.turn && reach(d.s, cell).length > 0,
      pick: () => sfx.tap(),
      drop(from, to) {
        if (!d.open || !reach(d.s, from).includes(to)) return false
        d.play({ from, to })
        return true
      },
    })
    const piece = (p: Pen, kind: Piece, x: number, y: number, k = 1) => p.at(x, y, () => {
      p.oval(0, 12, 17, 6, 'rgb(20 10 4 / 0.35)')
      if (kind === 1) {
        p.circle(0, 2, 16.5, '#5a221a')
        p.circle(0, -1.5, 16, '#a5402f')
        p.line([-6, -7.5, 6, 4.5], '#f3c3b5', 3.4)
        p.line([6, -7.5, -6, 4.5], '#f3c3b5', 3.4)
      } else {
        p.circle(0, 2, 16.5, '#a08a5e')
        p.circle(0, -1.5, 16, kind === 3 ? '#ffd766' : '#f7ecd2')
        if (kind === 3) {
          p.poly([-9, 5, -10, -8, -4.5, -2.5, 0, -11, 4.5, -2.5, 10, -8, 9, 5], '#8a4a12')
          p.rect(-9, 5.5, 18, 3, '#8a4a12', 1)
        } else p.poly([0, -9, 7, -5.5, 5.5, 3, 0, 7, -5.5, 3, -7, -5.5], '#8b7a50')
      }
    }, 0, k)
    return {
      state: d,
      down: (x, y) => carry.down(x, y),
      move: (x, y) => carry.move(x, y),
      up: (x, y, _, cancelled) => carry.up(x, y, cancelled),
      tap(x, y) {
        cursor.hide()
        carry.tap(x, y)
      },
      key(key) {
        if (cursor.key(key)) return true
        if (key === 'ok' && cursor.shown) return carry.ok(cursor.y * SIZE + cursor.x), true
        return false
      },
      draw(p) {
        p.still('hall', (q) => {
          q.sky('#6d5843', '#5d4b3a', '#43352a')
          q.rect(grid.x - 12, grid.y - 6, SIZE * CELL + 24, SIZE * CELL + 24, 'rgb(0 0 0 / 0.3)', 14)
          q.rect(grid.x - 12, grid.y - 12, SIZE * CELL + 24, SIZE * CELL + 24, '#7d5a38', 14)
          // A knot pattern on the rim, as on boards found in Ireland.
          for (let i = 0; i < 44; i++) for (const y of [grid.y - 6, grid.y + SIZE * CELL + 6]) q.ring(grid.x + 4 + i * 7.6, y, 3.2, '#a67f52', 1.4)
          const r = new Rng(2)
          for (let cell = 0; cell < SIZE * SIZE; cell++) {
            q.rect(grid.left(cell) + 1, grid.top(cell) + 1, CELL - 2, CELL - 2, (cell + Math.floor(cell / SIZE)) % 2 ? '#d9bd8d' : '#e3cb9f', 4)
            for (let i = 0; i < 3; i++) q.line([grid.left(cell) + 6, grid.top(cell) + r.range(6, 42), grid.left(cell) + CELL - 6, grid.top(cell) + r.range(6, 42)], 'rgb(120 80 40 / 0.08)', 2)
          }
          for (const cell of [THRONE, ...CORNERS]) {
            const x = grid.cx(cell)
            const y = grid.cy(cell)
            q.rect(grid.left(cell) + 1, grid.top(cell) + 1, CELL - 2, CELL - 2, '#c79a56', 4)
            q.ring(x, y, 14, '#8a5a24', 2.5)
            q.line([x - 14, y, x + 14, y], '#8a5a24', 2.5)
            q.line([x, y - 14, x, y + 14], '#8a5a24', 2.5)
          }
        })
        const s = d.s
        if (last) for (const cell of [last.from, last.to]) p.frame(grid.left(cell) + 2, grid.top(cell) + 2, CELL - 4, CELL - 4, 'rgb(255 255 255 / 0.75)', 2.5, 5)
        if (carry.from >= 0) {
          p.frame(grid.left(carry.from) + 2, grid.top(carry.from) + 2, CELL - 4, CELL - 4, '#1f7a4c', 4, 5)
          for (const to of reach(s, carry.from)) p.circle(grid.cx(to), grid.cy(to), 9, 'rgb(31 122 76 / 0.7)')
        }
        s.at.forEach((kind, cell) => {
          if (kind && slide?.to !== cell && !(carry.dragging && carry.from === cell)) piece(p, kind, grid.cx(cell), grid.cy(cell))
        })
        if (slide && s.at[slide.to]) piece(p, s.at[slide.to]!, slide.x, slide.y, 1.06)
        if (carry.dragging) piece(p, s.at[carry.from]!, carry.x, carry.y - 10, 1.15)
        cursor.draw(p, grid.x + cursor.x * CELL + 2, grid.y + cursor.y * CELL + 2, CELL - 4, CELL - 4, 5)
        for (const side of [0, 1] as const) {
          const x = side ? W - 92 : 92
          const active = s.turn === side && rules.winner(s) === null
          p.rect(x - 80, 44, 160, 48, active ? '#fff3dc' : 'rgb(255 255 255 / 0.14)', 24)
          piece(p, side ? 1 : 3, x - 55, 68, 0.95)
          p.text(d.name(side), x + 14, 69, 17, active ? '#3a2410' : '#d9c7ae', { max: 100 })
        }
        const wait = !d.open && d.name(s.turn) === word(lang, 'ai') && rules.winner(s) === null
        p.text(wait ? t.think : d.name(s.turn) === word(lang, 'you') ? word(lang, 'turn') : d.name(s.turn), W / 2, H - 104, 18, '#f3e3c8', { weight: 600 })
      },
    }
  },
})
