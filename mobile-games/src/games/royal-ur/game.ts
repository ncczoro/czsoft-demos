import { Buttons, define, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { choose, HOME, moves, pass, PIECES, play, ROSETTES, start, throwDice, winner } from './rules.ts'

const CELL = 56
const BX = W / 2 - CELL * 1.5
const BY = 62
/** Where a square lies: side 0 walks up the left column, side 1 up the right; both go down the middle. */
function cell(side: number, square: number): { x: number; y: number } {
  const [col, row] = square <= 4 ? [side * 2, 4 - square] : square <= 12 ? [1, square - 5] : [side * 2, 20 - square]
  return { x: BX + (col + 0.5) * CELL, y: BY + (row + 0.5) * CELL }
}
const LOOK = [
  { face: '#fdf3dc', edge: '#bfa676', dot: '#1d4f8c' },
  { face: '#2a2f45', edge: '#12141f', dot: '#f2c14e' },
] as const

export default define({
  id: 'royal-ur',
  bg: '#7a4a2a',
  text: {
    en: {
      title: 'Royal Game of Ur',
      how: ['Throw the dice, then tap a piece to move it. Bring all seven home.', 'Land on the other side to send that piece back. A rosette gives another throw.', 'The rosette in the middle is safe.'],
      options: ['Easy', 'Hard', 'Two players'],
      light: 'Light',
      dark: 'Dark',
      home: 'home',
      roll: 'Throw the dice',
      choose: 'Choose a piece',
      none: 'No move',
      zero: 'Nothing thrown',
      again: 'Throw again!',
      hit: 'Back to the start!',
      think: 'Thinking…',
      threw: 'throws',
    },
    vi: {
      title: 'Cờ Hoàng Gia Ur',
      how: ['Gieo xúc xắc rồi chạm vào quân để đi. Đưa cả bảy quân về đích.', 'Đi trúng quân bên kia thì quân đó về lại từ đầu. Ô hoa cho gieo thêm.', 'Ô hoa ở giữa bàn là nơi an toàn.'],
      options: ['Dễ', 'Khó', 'Hai người'],
      light: 'Trắng',
      dark: 'Đen',
      home: 'về đích',
      roll: 'Gieo xúc xắc',
      choose: 'Chọn một quân',
      none: 'Không đi được',
      zero: 'Gieo được 0',
      again: 'Gieo thêm lần nữa!',
      hit: 'Về lại từ đầu!',
      think: 'Đang nghĩ…',
      threw: 'gieo được',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, t, lang } = ctx
    const people = ctx.option === 2
    let s = start()
    let dice = [1, 0, 1, 0]
    let spin = 0
    let busy = false
    let at = 0
    let text: string = t.roll
    let slide: { side: number; piece: number; path: { x: number; y: number }[]; k: number } | null = null
    const name = (side: 0 | 1) => (people ? (side ? t.dark : t.light) : word(lang, side ? 'ai' : 'you'))
    const done = (side: 0 | 1) => s.at[side].filter((p) => p === HOME).length
    const hud = () => ctx.hud([name(0), `${done(0)}/${PIECES}`], [name(1), `${done(1)}/${PIECES}`])
    hud()
    const mine = () => people || s.turn === 0
    const wait = (side: number, i: number) => ({ x: side ? W - 34 : 34, y: 318 + i * 27 })
    const homeAt = (side: number, i: number) => ({ x: side ? W - 34 : 34, y: 232 - i * 27 })

    const roll = () => {
      if (busy || s.roll !== null || winner(s) !== null) return
      busy = true
      dice = throwDice(rng)
      const sum = dice.reduce((a, b) => a + b, 0)
      sfx.noise(160, 0.25, 900)
      fx.tween(420, (k) => (spin = 1 - k), () => {
        spin = 0
        s = { ...s, roll: sum }
        ctx.say(`${name(s.turn)} ${t.threw} ${sum}`)
        const list = moves(s)
        busy = false
        if (!list.length) {
          text = sum ? t.none : t.zero
          busy = true
          ctx.after(900, () => {
            s = pass(s)
            busy = false
            turn()
          })
        } else {
          text = t.choose
          at = 0
          if (!mine()) {
            busy = true
            ctx.after(450, () => {
              busy = false
              go(ctx.option === 0 && rng.chance(0.45) ? rng.pick(list) : choose(s, ctx.option === 0 ? 0 : 1, rng))
            })
          }
        }
        ctx.wake()
      })
    }
    const go = (piece: number) => {
      if (busy || s.roll === null || !moves(s).includes(piece)) return
      busy = true
      const side = s.turn
      const from = s.at[side][piece]!
      const to = from + s.roll
      const other = side ? 0 : 1
      const before = s
      const path = [from ? cell(side, from) : wait(side, s.at[side].filter((p) => !p).length - 1)]
      for (let q = from + 1; q <= to; q++) path.push(q === HOME ? homeAt(side, done(side)) : cell(side, q))
      s = play(s, piece)
      slide = { side, piece, path, k: 0 }
      sfx.pick()
      fx.tween(130 * (path.length - 1), (k) => slide && (slide.k = k), () => {
        slide = null
        busy = false
        hud()
        const gone = before.at[other].some((p, i) => p > 0 && s.at[other][i] === 0)
        const { x, y } = path.at(-1)!
        if (gone) {
          sfx.hit()
          fx.shake(5)
          fx.note(t.hit, W / 2, y - 34, '#ffffff', 20)
          fx.burst(x, y, LOOK[other].face, 16, 160)
        } else if (to === HOME) {
          sfx.good(8)
          fx.burst(x, y, '#ffd34d', 16, 150)
        } else if (ROSETTES.includes(to)) {
          sfx.good(5)
          fx.note(t.again, W / 2, y - 34, '#ffe9a8', 20)
        } else sfx.drop()
        const w = winner(s)
        if (w !== null) ctx.end({ won: people ? undefined : w === 0, title: people ? `${name(w)} ${word(lang, 'wins')}` : undefined, lines: [`${name(0)} ${done(0)}, ${name(1)} ${done(1)}`] })
        else turn()
      })
    }
    const turn = () => {
      text = mine() ? t.roll : t.think
      ctx.wake(80)
      if (!mine()) ctx.after(420, roll)
    }
    const button = new Buttons().add(t.roll, 214, 566, 134, roll, { key: 'r', off: () => busy || s.roll !== null || !mine() })
    const piece = (p: Pen, side: number, x: number, y: number, r = 18) => {
      const look = LOOK[side]!
      p.circle(x, y + 3, r, 'rgb(20 10 4 / 0.35)')
      p.circle(x, y + 1.5, r, look.edge)
      p.circle(x, y, r - 0.5, look.face)
      // Five dots, as on the pieces in the British Museum.
      for (const [dx, dy] of [[0, 0], [-1, -1], [1, -1], [-1, 1], [1, 1]] as const) p.circle(x + dx * r * 0.42, y + dy * r * 0.42, r * 0.15, look.dot)
    }
    const spotOf = (side: 0 | 1, i: number) => {
      const p = s.at[side][i]!
      if (p === HOME) return homeAt(side, s.at[side].slice(0, i).filter((q) => q === HOME).length)
      return p ? cell(side, p) : wait(side, s.at[side].slice(0, i).filter((q) => !q).length)
    }
    return {
      state: { get s() { return s } },
      tap(x, y) {
        if (button.tap(x, y)) return
        if (s.roll === null) {
          if (y > 540 && mine()) roll()
          return
        }
        if (!mine() || busy) return
        const list = moves(s)
        const near = list
          .map((i) => {
            const spot = spotOf(s.turn, i)
            // Any waiting piece stands for the one that can move.
            const far = s.at[s.turn][i] ? Math.hypot(spot.x - x, spot.y - y) : Math.abs(spot.x - x) < 30 && y > 296 && y < 510 ? 0 : 99
            return { i, far }
          })
          .sort((a, b) => a.far - b.far)[0]
        if (near && near.far < 32) go(near.i)
        else sfx.bad()
      },
      key(key) {
        if (key === 'r') return roll(), true
        if (!mine()) return key === 'ok'
        const list = moves(s)
        if (key === 'ok') {
          if (s.roll === null) roll()
          else if (list.length) go(list[at % list.length]!)
          return true
        }
        if (s.roll === null || !list.length) return key.length > 1
        if (key === 'left' || key === 'up') at = (at + list.length - 1) % list.length
        else if (key === 'right' || key === 'down') at = (at + 1) % list.length
        else return false
        return true
      },
      draw(p) {
        p.still('table', (q) => {
          q.sky('#94603a', '#7a4a2a', '#5c351d')
          const r = new Rng(5)
          for (let i = 0; i < 24; i++) q.line([0, i * 28 + r.range(-8, 8), W, i * 28 + r.range(-8, 8)], 'rgb(0 0 0 / 0.06)', r.range(2, 8))
          const box = (col: number, row: number, cols: number, rows: number, grow: number, color: string) => q.rect(BX + col * CELL - grow, BY + row * CELL - grow, cols * CELL + grow * 2, rows * CELL + grow * 2, color, grow + 2)
          for (const [grow, dy, color] of [[9, 6, 'rgb(0 0 0 / 0.3)'], [9, 0, '#2c1a10'], [4, 0, '#d8b67a']] as const) q.at(0, dy, () => {
            box(0, 0, 3, 4, grow, color)
            box(1, 3, 1, 4, grow, color)
            box(0, 6, 3, 2, grow, color)
          })
          const square = (col: number, row: number, n: number) => {
            const x = BX + col * CELL
            const y = BY + row * CELL
            const cx = x + CELL / 2
            const cy = y + CELL / 2
            q.rect(x + 2, y + 2, CELL - 4, CELL - 4, '#f0e0b9', 4)
            q.frame(x + 5, y + 5, CELL - 10, CELL - 10, '#2f5f9a', 1.6, 3)
            if (ROSETTES.includes(n)) {
              for (let i = 0; i < 8; i++) q.at(cx, cy, () => q.oval(0, -10.5, 4.2, 9.5, i % 2 ? '#c8442f' : '#2f5f9a'), (i * Math.PI) / 4)
              q.circle(cx, cy, 4.5, '#f0e0b9')
            } else if (n % 3 === 0) for (const dx of [-1, 1]) for (const dy of [-1, 1]) {
              q.circle(cx + dx * 9.5, cy + dy * 9.5, 6, '#2f5f9a')
              q.circle(cx + dx * 9.5, cy + dy * 9.5, 3, '#f0e0b9')
            } else for (const [dx, dy] of [[0, 0], [-1, -1], [1, -1], [-1, 1], [1, 1]] as const) q.circle(cx + dx * 10, cy + dy * 10, 3.6, n % 2 ? '#c8442f' : '#2f5f9a')
          }
          for (let n = 1; n <= 14; n++) for (const side of n > 4 && n < 13 ? [0] : [0, 1]) {
            const { x, y } = cell(side, n)
            square((x - BX) / CELL - 0.5, (y - BY) / CELL - 0.5, n)
          }
        })
        for (const side of [0, 1] as const) {
          const x = side ? W - 34 : 34
          const active = s.turn === side && winner(s) === null
          p.text(name(side), side ? W - 10 : 10, 34, 14, active ? '#ffffff' : '#d6b490', { align: side ? 'right' : 'left', max: 74 })
          p.text(`${done(side)}/${PIECES}`, x, 264, 15, '#ffe9a8')
          for (let i = 0; i < PIECES; i++) p.ring(x, 232 - i * 27, 11, 'rgb(255 255 255 / 0.16)', 2)
        }
        const list = s.roll !== null && !busy && mine() ? moves(s) : []
        for (const side of [0, 1] as const) s.at[side].forEach((where, i) => {
          if (slide && slide.side === side && slide.piece === i) return
          const { x, y } = spotOf(side, i)
          piece(p, side, x, y, where && where < HOME ? 18 : 12)
          if (side !== s.turn || !list.includes(i)) return
          const chosen = list[at % list.length] === i
          p.ring(x, y, where ? 23 : 17, chosen ? '#ffffff' : HUES[2]!.light, chosen ? 4 : 3)
          // Where this piece would land.
          const to = where + s.roll!
          if (chosen) {
            const goal = to === HOME ? homeAt(side, done(side)) : cell(side, to)
            p.ring(goal.x, goal.y, to === HOME ? 13 : 20, 'rgb(31 122 76 / 0.95)', 4)
          }
        })
        if (slide) {
          const step = slide.k * (slide.path.length - 1)
          const i = Math.min(slide.path.length - 2, Math.floor(step))
          const a = slide.path[i]!
          const b = slide.path[i + 1]!
          const k = step - i
          piece(p, slide.side, a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k - (ctx.reduced ? 0 : Math.sin(k * Math.PI) * 10), 19)
        }
        dice.forEach((on, i) => p.at(36 + i * 44, 590 - (ctx.reduced ? 0 : Math.sin(spin * Math.PI) * 26), () => {
          p.poly([0, -19, 18, 13, -18, 13], '#d9d2c2')
          p.poly([0, -19, 0, 4, -18, 13], '#f4efe4')
          p.poly([0, 4, 18, 13, -18, 13], '#b8ae99')
          if (on && !spin) p.circle(0, -13, 5.5, '#c8442f')
        }, spin * (4 + i)))
        if (s.roll !== null) p.text(s.roll, 196, 590, 30, '#ffffff', { weight: 800 })
        if (mine() && s.roll === null && !busy) button.draw(p)
        else p.text(text, 281, 590, 16, '#ffe9d0', { max: 140, weight: 600 })
      },
    }
  },
})
