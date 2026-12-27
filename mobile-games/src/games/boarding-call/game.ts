import { Buttons, define, easeInOut, Grid, HUES, W, word, type Pen } from '../../engine/index.ts'
import { BENCH, call, copy, FREE, left, make, SEATS, solve, stuck, WALL, way, type State } from './rules.ts'

const STOP = 74
const BENCH_Y = 164
const SKIN = ['#f3cfa8', '#c98d5e', '#8a5a3a', '#e8b98c', '#6b4329']

export default define({
  id: 'boarding-call',
  bg: '#27313f',
  levels: true,
  text: {
    en: {
      title: 'Boarding Call',
      how: ['Tap people to call them. Each bus takes one colour.', 'The others wait on the bench: five places, no more.'],
      left: 'Waiting',
      buses: 'Buses',
      full: 'The bench is full',
      names: ['red', 'amber', 'green', 'blue', 'violet', 'pink', 'teal', 'sand'],
      free: 'can leave',
      blocked: 'blocked',
      bus: 'Bus',
      bench: 'Bench',
      empty: 'empty',
    },
    vi: {
      title: 'Mời Khách Lên Xe',
      how: ['Chạm vào khách để mời. Mỗi xe chở một màu.', 'Người khác màu ngồi chờ ở ghế: chỉ có năm chỗ.'],
      left: 'Khách',
      buses: 'Xe',
      full: 'Ghế chờ đã đầy',
      names: ['đỏ', 'cam', 'lục', 'lam', 'tím', 'hồng', 'ngọc', 'cát'],
      free: 'đi được',
      blocked: 'bị chặn',
      bus: 'Xe',
      bench: 'Ghế chờ',
      empty: 'trống',
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    let s = make(ctx.level)
    const history: State[] = []
    const cell = Math.min(344 / s.cols, 336 / s.rows, 62)
    const grid = new Grid(s.cols, s.rows, (W - s.cols * cell) / 2, 214 + (336 - s.rows * cell) / 2, cell)
    /** The person on the way, and the bus rolling in. */
    let walk: { colour: number; path: [number, number][]; k: number; id: number } | null = null
    let roll = 0
    let waiting = -1
    let tip = -1
    let shaken = -1
    let jolt = 0
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [t.left, left(s)], [t.buses, s.buses.length - s.bus])
    hud()
    const seat = (i: number): [number, number] => [92 + i * 44, BENCH_Y]

    const tapped = (i: number) => {
      if (i < 0 || s.hall[i]! < 0) return
      // One tap ahead is remembered, so quick players are not slowed down.
      if (walk) return void (waiting = i)
      tip = -1
      const path = way(s, i)
      const before = copy(s)
      const colour = s.hall[i]!
      const to = call(s, i)
      if (!to || !path) {
        sfx.bad()
        shaken = i
        fx.tween(260, (k) => (jolt = Math.sin(k * 19) * (1 - k) * 5), () => (shaken = -1))
        if (path) {
          fx.note(t.full, W / 2, 196, '#ffffff', 18)
          ctx.say(t.full)
        } else ctx.say(t.blocked)
        return
      }
      history.push(before)
      sfx.pick()
      const points = path.map((c): [number, number] => [grid.cx(c), grid.cy(c)])
      points.push([points.at(-1)![0], 196], to === 'bus' ? [150 + before.aboard * 40, STOP] : seat(before.bench.length))
      const after = s
      s = before
      s.hall[i] = FREE
      const now = (walk = { colour, path: points, k: 0, id: i })
      fx.tween(170 + path.length * 40, (k) => (now.k = k), () => {
        walk = null
        s = after
        history.at(-1)!.hall[i] = colour
        hud()
        if (to === 'bus') sfx.good(before.aboard * 2)
        else sfx.drop()
        if (s.bus > before.bus) {
          fx.tween(420, (k) => (roll = 1 - easeInOut(k)))
          sfx.tone(160, 260, { type: 'sine', vol: 0.5, slide: 240 })
        }
        ctx.say(`${t.bus}: ${s.buses[s.bus] === undefined ? '-' : t.names[s.buses[s.bus]!]}. ${t.bench} ${s.bench.length}/${BENCH}`)
        if (!left(s)) return ctx.end({ won: true, next: true, delay: 900 })
        if (stuck(s)) return ctx.end({ won: false, title: t.full, delay: 900 })
        const next = waiting
        waiting = -1
        tapped(next)
      })
    }
    const buttons = new Buttons()
      .add(word(lang, 'undo'), 60, 580, 112, () => {
        if (walk) return
        s = history.pop()!
        tip = -1
        hud()
        sfx.tap()
      }, { key: 'back', off: () => !history.length })
      .add(word(lang, 'hint'), 188, 580, 112, () => {
        if (walk) return
        tip = solve(s)?.[0] ?? -1
        if (tip < 0) sfx.bad()
        else sfx.pick()
      }, { key: 'h' })

    const person = (p: Pen, colour: number, x: number, y: number, r: number, id: number) => {
      const h = HUES[colour]!
      p.oval(x, y + r * 0.95, r * 0.75, r * 0.22, 'rgb(0 0 0 / 0.28)')
      p.rect(x - r * 0.62, y - r * 0.12 + 2, r * 1.24, r * 1.05, h.edge, r * 0.42)
      p.rect(x - r * 0.62, y - r * 0.12, r * 1.24, r, h.face, r * 0.42)
      p.circle(x, y - r * 0.5, r * 0.46, SKIN[id % 5]!)
      p.shape(h.edge, (c) => c.arc(x, y - r * 0.56, r * 0.48, Math.PI, 0))
      p.mark(colour, x, y + r * 0.38, r * 0.26, h.light)
    }
    const bus = (p: Pen, colour: number, x: number, seats: number) => {
      const h = HUES[colour]!
      p.rect(x, 34, 170, 76, h.edge, 16)
      p.rect(x, 28, 170, 74, h.face, 16)
      p.rect(x + 8, 36, 124, 40, '#1b2431', 8)
      p.rect(x + 138, 36, 26, 40, '#bfe2f5', 6)
      for (let i = 0; i < SEATS; i++) {
        if (i < seats) person(p, colour, x + 30 + i * 40, 60, 15, i * 3 + colour)
        else p.rect(x + 18 + i * 40, 50, 24, 22, '#36455a', 6)
      }
      p.mark(colour, x + 84, 89, 8, h.light)
      for (const wx of [32, 138]) {
        p.circle(x + wx, 108, 12, '#14181f')
        p.circle(x + wx, 108, 5, '#8b95a3')
      }
    }

    return {
      get state() {
        return s
      },
      tap(x, y) {
        grid.cursor.hide()
        if (!buttons.tap(x, y)) tapped(grid.at(x, y))
      },
      key(key) {
        if (grid.cursor.key(key)) {
          const c = s.hall[grid.here]!
          ctx.say(c < 0 ? t.empty : `${t.names[c]}, ${way(s, grid.here) ? t.free : t.blocked}`)
          return true
        }
        if (key === 'ok') return tapped(grid.here), true
        return buttons.key(key)
      },
      draw(p) {
        p.still('hall', (q) => {
          q.sky('#8fb3c9', '#5d7488', '#27313f')
          q.rect(0, 18, W, 108, '#3b4350')
          q.rect(0, 116, W, 5, '#2b323d')
          for (let x = 6; x < W; x += 52) q.rect(x, 20, 28, 3, '#e8e2c8', 1.5)
          q.rect(0, 126, W, 520, '#cbbfa8')
          for (let y = 126; y < 640; y += 40) for (let x = (y / 40) % 2 ? 0 : 40; x < W; x += 80) q.rect(x, y, 40, 40, '#c3b69e')
          q.rect(62, BENCH_Y - 20, 236, 44, '#6b4a30', 14)
          q.rect(62, BENCH_Y - 24, 236, 44, '#96694a', 14)
          for (let i = 0; i < BENCH; i++) q.circle(...seat(i), 16, '#7d553a')
          q.rect(grid.x - 8, grid.y - 8, s.cols * cell + 16, s.rows * cell + 16, '#8d7f68', 14)
          q.rect(grid.x - 5, grid.y - 8, s.cols * cell + 10, s.rows * cell + 13, '#e6dcc8', 12)
          s.hall.forEach((c, i) => {
            if (c !== WALL) return q.rect(grid.left(i) + 2, grid.top(i) + 2, cell - 4, cell - 4, '#ddd1ba', 8)
            // A planter: nobody passes here.
            q.rect(grid.left(i) + 4, grid.top(i) + cell * 0.45, cell - 8, cell * 0.48, '#8a5a3c', 5)
            for (const [dx, dy, r] of [[0.32, 0.4, 0.2], [0.66, 0.4, 0.2], [0.5, 0.24, 0.22]]) q.circle(grid.left(i) + cell * dx!, grid.top(i) + cell * dy!, cell * r!, '#4c8a55')
          })
        })
        // The bus at the stop and the one behind it.
        const next = s.buses[s.bus + 1]
        if (next !== undefined) bus(p, next, -112 - roll * 190, 0)
        if (s.buses[s.bus] !== undefined) bus(p, s.buses[s.bus]!, 120 - roll * 232, s.aboard)
        if (roll && s.bus) bus(p, s.buses[s.bus - 1]!, 120 + (1 - roll) * 260, SEATS)
        s.bench.forEach((c, i) => person(p, c, seat(i)[0], BENCH_Y - 4, 17, i + c))
        s.hall.forEach((c, i) => {
          if (c < 0) return
          const free = !!way(s, i)
          const x = grid.cx(i) + (shaken === i ? jolt : 0)
          if (tip === i) p.circle(x, grid.cy(i), cell * 0.48, '#ffffff')
          p.fade(free ? 1 : 0.5, () => person(p, c, x, grid.cy(i), cell * 0.4, i))
        })
        grid.draw(p)
        if (walk) {
          const at = walk.k * (walk.path.length - 1)
          const n = Math.min(Math.floor(at), walk.path.length - 2)
          const [ax, ay] = walk.path[n]!
          const [bx, by] = walk.path[n + 1]!
          person(p, walk.colour, ax + (bx - ax) * (at - n), ay + (by - ay) * (at - n) - Math.abs(Math.sin(at * Math.PI)) * 5, cell * 0.4, walk.id)
        }
        buttons.draw(p)
      },
    }
  },
})
