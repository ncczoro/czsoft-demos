import { Carry, define, easeBack, Grid, HUES, W, word } from '../../engine/index.ts'
import { drawGuest, drawItem } from './art.ts'
import { brew, COLS, drop, filling, hope, ROWS, serve, start } from './rules.ts'

const CELL = 62
const COUNTER = 118

export default define({
  id: 'merge-cafe',
  bg: '#3a2620',
  levels: true,
  text: {
    en: {
      title: 'Merge Café',
      how: ['Tap a machine, then drag two of a kind together.', 'Tap a guest when their order is ready.'],
      day: 'Day',
      beans: 'Beans',
      guests: 'Guests',
      tips: 'Tips',
      full: 'The table is full',
      names: [
        ['beans', 'espresso', 'cappuccino', 'iced coffee', 'filter coffee', 'sundae'],
        ['dough', 'cookie', 'loaf', 'cupcake', 'doughnut', 'cake'],
      ],
      machines: ['Coffee', 'Oven'],
      ready: 'ready to serve',
      empty: 'empty',
    },
    vi: {
      title: 'Quán Cà Phê Ghép Món',
      how: ['Chạm vào máy, rồi kéo hai món giống nhau vào nhau.', 'Chạm vào khách khi món của họ đã sẵn sàng.'],
      day: 'Ngày',
      beans: 'Nguyên liệu',
      guests: 'Khách',
      tips: 'Tiền boa',
      full: 'Bàn đã đầy',
      names: [
        ['hạt cà phê', 'cà phê espresso', 'cà phê cappuccino', 'cà phê đá', 'cà phê phin giấy', 'kem ly'],
        ['bột', 'bánh quy', 'ổ bánh mì', 'bánh cupcake', 'bánh vòng', 'bánh kem'],
      ],
      machines: ['Pha cà phê', 'Lò bánh'],
      ready: 'có thể phục vụ',
      empty: 'trống',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(ctx.level)
    const grid = new Grid(COLS, ROWS, (W - COLS * CELL) / 2, 168, CELL)
    /** Cells that pop as something new arrives. */
    const pop = new Map<number, number>()
    /** Keyboard: 0 the guests, 1 the table, 2 the machines. */
    let zone = 1
    let side = 0
    const hud = () => ctx.hud([t.day, ctx.level], [t.beans, s.beans], [t.guests, `${s.served}/${s.total}`])
    hud()
    const arrive = (cell: number) => fx.tween(220, (k) => pop.set(cell, easeBack(k)), () => pop.delete(cell))
    const name = (cell: number) => {
      const item = s.board[cell]
      return item ? t.names[item.chain]![item.rank - 1]! : t.empty
    }
    const check = () => {
      if (!s.orders.length) ctx.end({ won: true, next: true, lines: [`${t.tips} ${s.tips}`], delay: 900 })
      else if (!hope(s)) ctx.end({ won: false, title: word(lang, 'lost'), lines: [`${t.guests} ${s.served}/${s.total}`], delay: 900 })
    }
    const machine = (chain: 0 | 1) => {
      const cell = brew(s, chain, rng)
      if (cell < 0) {
        sfx.bad()
        if (s.beans) fx.note(t.full, W / 2, 330, '#ffffff', 20)
        return
      }
      sfx.pick()
      arrive(cell)
      ctx.say(name(cell))
      hud()
      check()
    }
    const guest = (i: number) => {
      const order = s.orders[i]
      if (!order) return
      const x = 62 + i * 118
      const tip = serve(s, i)
      if (!tip) {
        ctx.say(order.wants.map((w) => t.names[w.chain]![w.rank - 1]).join(', '))
        return sfx.tap()
      }
      sfx.good(5)
      fx.note(`+${tip}`, x, 50, '#ffe08a', 26)
      fx.burst(x, 60, '#ffe08a', 14)
      hud()
      check()
    }
    const carry = new Carry({
      at: (x, y) => grid.at(x, y),
      can: (cell) => !!s.board[cell],
      pick: () => sfx.pick(),
      drop(from, to) {
        if (to < 0) return false
        if (drop(s, from, to) === 'merge') {
          const { chain, rank } = s.board[to]!
          sfx.good(rank)
          arrive(to)
          fx.burst(grid.cx(to), grid.cy(to), chain ? HUES[5]!.light : '#e8c9a0', 10)
        } else sfx.drop()
        ctx.say(name(to))
        check()
        return true
      },
    })

    return {
      state: s,
      down(x, y) {
        grid.cursor.hide()
        carry.down(x, y)
      },
      move: (x, y) => carry.move(x, y),
      up: (x, y, _finger, cancelled) => carry.up(x, y, cancelled),
      tap(x, y) {
        if (carry.tap(x, y)) return
        if (y < COUNTER + 30) guest(Math.floor(x / 120))
        else if (y > 500) machine(x < W / 2 ? 0 : 1)
      },
      key(key) {
        if (key === 'up' || key === 'down') {
          const step = key === 'up' ? -1 : 1
          const edge = grid.cursor.y === (step < 0 ? 0 : ROWS - 1)
          if (grid.cursor.shown && (zone !== 1 || edge)) {
            zone = Math.max(0, Math.min(2, zone + step))
            return true
          }
        }
        if (zone === 1) {
          if (grid.cursor.key(key)) return ctx.say(name(grid.here)), true
          if (key === 'ok') return carry.ok(grid.here), true
        } else if (key === 'left' || key === 'right') {
          const n = zone ? 2 : 3
          side = (side + (key === 'left' ? n - 1 : 1)) % n
          return true
        } else if (key === 'ok') return zone ? machine((side % 2) as 0 | 1) : guest(side), true
        return false
      },
      draw(p) {
        p.still('cafe', (q) => {
          q.sky('#8a5a44', '#5c3a2d', '#3a2620')
          for (let x = 0; x < W; x += 40) q.rect(x, 0, 20, COUNTER, 'rgb(255 255 255 / 0.05)')
          q.rect(0, COUNTER, W, 34, '#2a1913')
          q.rect(0, COUNTER - 4, W, 14, '#c9925d')
          q.rect(grid.x - 10, grid.y - 10, COLS * CELL + 20, ROWS * CELL + 24, '#24150f', 20)
          q.rect(grid.x - 10, grid.y - 14, COLS * CELL + 20, ROWS * CELL + 24, '#a06f49', 20)
          for (let i = 0; i < COLS * ROWS; i++) q.rect(grid.left(i) + 2, grid.top(i) + 2, CELL - 4, CELL - 4, (i % 2 ? '#c49468' : '#cfa078'), 12)
        })
        s.orders.forEach((order, i) => {
          const x = 36 + i * 118
          const ready = !!filling(s, order)
          drawGuest(p, order.guest, x, 74, ready ? 1 : 0)
          const wide = order.wants.length > 1 ? 66 : 42
          p.rect(x + 14, 8, wide, 42, ready ? '#c9f7c5' : '#fffaf2', 12)
          p.poly([x + 20, 46, x + 34, 48, x + 16, 58], ready ? '#c9f7c5' : '#fffaf2')
          order.wants.forEach((w, n) => drawItem(p, w, x + 35 + n * 29, 28, 0.72))
          if (ready) {
            p.circle(x + 22, 92, 11, '#2f8f46')
            p.line([x + 17, 92, x + 21, 97, x + 28, 87], '#ffffff', 3)
          }
          if (zone === 0 && grid.cursor.shown && side % 3 === i) p.frame(x - 28, 2, 114, 114, '#ffffff', 3, 14)
        })
        const held = s.board[carry.from]
        const over = carry.dragging ? grid.at(carry.x, carry.y) : -1
        s.board.forEach((item, i) => {
          if (!item) return
          const mate = held && held !== item && held.chain === item.chain && held.rank === item.rank
          if (mate || i === over) p.frame(grid.left(i) + 2, grid.top(i) + 2, CELL - 4, CELL - 4, mate ? '#ffffff' : 'rgb(255 255 255 / 0.4)', 3, 12)
          if (held === item && carry.dragging) return
          const scale = 1.18 * (pop.get(i) ?? 1)
          if (held === item) p.rect(grid.left(i) + 2, grid.top(i) + 2, CELL - 4, CELL - 4, 'rgb(255 255 255 / 0.4)', 12)
          drawItem(p, item, grid.cx(i), grid.cy(i) - 2, scale)
          for (let n = 0; n < item.rank; n++) p.circle(grid.cx(i) + (n - (item.rank - 1) / 2) * 6, grid.top(i) + CELL - 8, 1.9, '#5a3521')
        })
        if (zone === 1) grid.draw(p, 12)
        for (const chain of [0, 1] as const) {
          const x = chain ? 188 : 26
          p.fade(s.beans ? 1 : 0.45, () => {
            p.tile(x, 516, 146, 92, HUES[chain ? 0 : 7]!, 18, 6)
            if (chain) {
              p.rect(x + 14, 530, 58, 64, '#3b1512', 8)
              p.rect(x + 20, 550, 46, 36, '#ffb35c', 6)
              p.rect(x + 20, 536, 46, 7, '#ffa49d', 3)
            } else {
              p.rect(x + 14, 530, 58, 16, '#4b3423', 5)
              p.rect(x + 20, 546, 12, 48, '#4b3423')
              p.rect(x + 14, 586, 58, 9, '#4b3423', 4)
              p.rect(x + 50, 546, 9, 9, '#2a1b10')
              p.at(x + 54, 572, () => drawItem(p, { chain: 0, rank: 2 }, 0, 0, 0.8))
            }
            p.lines(t.machines[chain]!, x + 108, 562, 66, 17, '#1d120c', { weight: 700 })
          })
          if (zone === 2 && grid.cursor.shown && side % 2 === chain) p.frame(x - 4, 512, 154, 104, '#ffffff', 3, 20)
        }
        if (held && carry.dragging) drawItem(p, held, carry.x, carry.y - 26, 1.45)
      },
    }
  },
})
