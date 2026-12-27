import { Buttons, clamp, Cursor, define, easeInOut, easeOut, HUES, W, word, type Hue, type Pen } from '../../engine/index.ts'
import { EXIT, free, load, move, N, reach, solve, type Car, type Move } from './rules.ts'

const CELL = 54
const X = (W - N * CELL) / 2
const Y = 120
const MINE: Hue = { face: '#f4f1ea', edge: '#a9a294', light: '#ffffff' }

export default define({
  id: 'let-me-out',
  bg: '#2b2f38',
  levels: true,
  text: {
    en: {
      title: 'Let Me Out',
      how: ['Slide the cars to open a way.', 'Drive the white car out on the right.'],
      par: 'Par',
      mine: 'white car',
      car: 'car',
      back: 'back',
      on: 'forward',
      road: 'empty',
    },
    vi: {
      title: 'Mở Đường Lấy Xe',
      how: ['Trượt các xe để mở lối đi.', 'Đưa xe trắng ra cửa bên phải.'],
      par: 'Chuẩn',
      mine: 'xe trắng',
      car: 'xe',
      back: 'lùi',
      on: 'tiến',
      road: 'trống',
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    const { cars, par } = load(ctx.level)
    const s = { cars, moves: 0 }
    const history: Car[][] = []
    const cursor = new Cursor(N, N, 0, EXIT)
    let held = -1
    let grab = 0
    /** How far the held or gliding car is drawn from its place, in cells. */
    let off = 0
    let picked = -1
    let tip: Move | null = null
    let away = 0
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [word(lang, 'moves'), s.moves], [t.par, par])
    hud()

    const at = (cx: number, cy: number) => s.cars.findIndex((c) => (c.across ? cy === c.y && cx >= c.x && cx < c.x + c.length : cx === c.x && cy >= c.y && cy < c.y + c.length))
    const under = (x: number, y: number) => at(Math.floor((x - X) / CELL), Math.floor((y - Y) / CELL))
    const play = (n: number, by: number, from = 0) => {
      if (!by) return
      history.push(s.cars)
      s.cars = move(s.cars, [n, by])
      s.moves++
      tip = null
      hud()
      held = n
      off = from - by
      const start = off
      sfx.drop()
      fx.tween(110, (k) => (off = start * (1 - easeOut(k))), () => {
        held = -1
        off = 0
        ctx.say(`${n ? `${t.car} ${n}` : t.mine}: ${reach(s.cars, n).map(Math.abs).join(' / ')}`)
        if (!free(s.cars)) return
        fx.tween(520, (k) => (away = easeInOut(k) * 4))
        ctx.end({ won: true, next: true, title: word(lang, 'solved'), lines: [`${word(lang, 'moves')} ${s.moves} · ${t.par} ${par}`], delay: 900 })
      })
    }

    const buttons = new Buttons()
      .add(word(lang, 'undo'), 60, 530, 112, () => {
        if (fx.moving) return
        s.cars = history.pop()!
        s.moves++
        tip = null
        hud()
        sfx.tap()
      }, { key: 'back', off: () => !history.length })
      .add(word(lang, 'hint'), 188, 530, 112, () => {
        if (fx.moving) return
        tip = solve(s.cars)?.[0] ?? null
        sfx.pick()
      }, { key: 'h' })

    const drawCar = (p: Pen, car: Car, n: number, shift: number) => {
      const hue = n ? HUES[(n * 3) % 8]! : MINE
      const long = car.length * CELL - 8
      const wide = CELL - 14
      p.at(X + (car.x + (car.across ? car.length / 2 + shift : 0.5)) * CELL, Y + (car.y + (car.across ? 0.5 : car.length / 2 + shift)) * CELL, () => {
        for (const wx of [-long * 0.3, long * 0.3]) for (const wy of [-wide / 2 - 1, wide / 2 - 4]) p.rect(wx - 6, wy, 12, 5, '#101317', 2)
        p.rect(-long / 2, -wide / 2 + 3, long, wide, hue.edge, 11)
        p.rect(-long / 2, -wide / 2, long, wide, hue.face, 11)
        // Glass front and back, then the roof.
        const cab = car.length > 2 ? long * 0.24 : long * 0.16
        p.rect(cab, -wide / 2 + 5, 11, wide - 10, '#22303f', 4)
        if (car.length > 2) {
          p.rect(-long / 2 + 6, -wide / 2 + 5, long * 0.62, wide - 10, hue.edge, 5)
          p.rect(-long / 2 + 8, -wide / 2 + 6, long * 0.62 - 4, wide - 14, hue.light, 4)
        } else {
          p.rect(-long * 0.36, -wide / 2 + 6, 8, wide - 12, '#22303f', 3)
          p.rect(-long * 0.24, -wide / 2 + 6, long * 0.38, wide - 12, hue.light, 5)
        }
        for (const wy of [-wide / 2 + 5, wide / 2 - 11]) p.rect(long / 2 - 5, wy, 5, 6, '#fff1a8', 2)
        if (!n) p.heart(-long * 0.05, 0, 7, HUES[0]!.face)
      }, car.across ? 0 : -Math.PI / 2)
    }

    return {
      state: s,
      down(x, y) {
        cursor.hide()
        if (fx.moving) return
        held = under(x, y)
        off = 0
        grab = held >= 0 && s.cars[held]!.across ? x : y
      },
      move(x, y) {
        if (held < 0 || fx.moving) return
        const [a, b] = reach(s.cars, held)
        off = clamp(((s.cars[held]!.across ? x : y) - grab) / CELL, a, b)
      },
      up(_x, _y, _finger, cancelled) {
        if (held < 0 || fx.moving) return
        const by = cancelled ? 0 : Math.round(off)
        if (by) return play(held, by, off)
        off = 0
        held = -1
      },
      tap(x, y) {
        if (buttons.tap(x, y) || fx.moving) return
        const n = under(x, y)
        // Two taps instead of a drag: the car, then an empty place in line with it.
        if (picked >= 0 && n < 0) {
          const car = s.cars[picked]!
          const cell = car.across ? Math.floor((x - X) / CELL) : Math.floor((y - Y) / CELL)
          const inLine = car.across ? Math.floor((y - Y) / CELL) === car.y : Math.floor((x - X) / CELL) === car.x
          const from = car.across ? car.x : car.y
          const [a, b] = reach(s.cars, picked)
          const by = cell < from ? cell - from : cell - (from + car.length - 1)
          if (inLine && by >= a && by <= b) play(picked, by)
          picked = -1
          return
        }
        picked = n === picked ? -1 : n
        if (n >= 0) sfx.pick()
      },
      key(key) {
        if (fx.moving) return true
        if (picked >= 0 && ['left', 'right', 'up', 'down'].includes(key)) {
          const by = key === 'left' || key === 'up' ? -1 : 1
          const car = s.cars[picked]!
          const [a, b] = reach(s.cars, picked)
          if (car.across === (key === 'left' || key === 'right') && by >= a && by <= b) {
            play(picked, by)
            if (car.across) cursor.x = clamp(cursor.x + by, 0, N - 1)
            else cursor.y = clamp(cursor.y + by, 0, N - 1)
          } else sfx.bad()
          return true
        }
        if (cursor.key(key)) {
          const n = at(cursor.x, cursor.y)
          ctx.say(n < 0 ? t.road : `${n ? `${t.car} ${n}` : t.mine}: ${t.back} ${-reach(s.cars, n)[0]}, ${t.on} ${reach(s.cars, n)[1]}`)
          return true
        }
        if (key === 'ok') return (picked = picked >= 0 ? -1 : at(cursor.x, cursor.y)), sfx.pick(), true
        return buttons.key(key)
      },
      draw(p) {
        p.still('park', (q) => {
          q.sky('#3a404c', '#2b2f38')
          q.rect(X - 14, Y - 14, N * CELL + 28, N * CELL + 28, '#8d95a3', 14)
          q.rect(X - 6, Y - 6, N * CELL + 12, N * CELL + 12, '#4a515f', 8)
          // The way out.
          q.rect(X + N * CELL - 2, Y + EXIT * CELL - 2, 40, CELL + 4, '#4a515f')
          for (let i = 0; i <= N; i++) q.rect(X + i * CELL - 1, Y, 2, N * CELL, 'rgb(255 255 255 / 0.1)')
          for (let i = 0; i <= N; i++) q.rect(X, Y + i * CELL - 1, N * CELL, 2, 'rgb(255 255 255 / 0.1)')
          for (let i = 0; i < 3; i++) q.poly([X + (3.6 + i * 0.8) * CELL, Y + (EXIT + 0.3) * CELL, X + (3.9 + i * 0.8) * CELL, Y + (EXIT + 0.5) * CELL, X + (3.6 + i * 0.8) * CELL, Y + (EXIT + 0.7) * CELL], '#ffd75e')
        })
        s.cars.forEach((car, n) => {
          const shift = (n === held ? off : 0) + (n ? 0 : away)
          if (n === picked) {
            p.frame(X + car.x * CELL + 1, Y + car.y * CELL + 1, (car.across ? car.length : 1) * CELL - 2, (car.across ? 1 : car.length) * CELL - 2, '#ffffff', 3, 12)
          }
          drawCar(p, car, n, shift)
          if (tip?.[0] === n) {
            const cx = X + (car.x + (car.across ? car.length / 2 : 0.5)) * CELL
            const cy = Y + (car.y + (car.across ? 0.5 : car.length / 2)) * CELL
            p.at(cx, cy, () => {
              p.poly([-12, -12, 14, 0, -12, 12], '#10151f')
              p.poly([-9, -8, 9, 0, -9, 8], '#ffd75e')
            }, (car.across ? 0 : Math.PI / 2) + (tip[1] < 0 ? Math.PI : 0))
          }
        })
        cursor.draw(p, X + cursor.x * CELL, Y + cursor.y * CELL, CELL, CELL)
        buttons.draw(p)
      },
    }
  },
})
