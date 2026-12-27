import { Buttons, define, easeBack, Grid, HUES, W, word, type Pen } from '../../engine/index.ts'
import { count, deduce, lay, reveal, ring, start, won } from './rules.ts'

const INK = ['', '#2a6fc4', '#2b7f45', '#c23a30', '#6a3fb5', '#a3560c', '#0d7a7a', '#3a3a44', '#77777f']
const COATS = [['#f0a04b', '#c97722'], ['#6d6d78', '#484852'], ['#f3ead9', '#cbbfa6'], ['#3d3a45', '#25232b']] as const

function cat(p: Pen, x: number, y: number, r: number, coat: number, awake: boolean): void {
  const [face, shade] = COATS[coat % COATS.length]!
  p.poly([x - r * 0.85, y - r * 0.2, x - r * 0.75, y - r, x - r * 0.15, y - r * 0.6], shade)
  p.poly([x + r * 0.85, y - r * 0.2, x + r * 0.75, y - r, x + r * 0.15, y - r * 0.6], shade)
  p.oval(x, y, r * 0.92, r * 0.78, face)
  const ink = coat % COATS.length === 3 ? '#f5d9a0' : '#2a2320'
  for (const side of [-1, 1]) {
    if (awake) {
      p.circle(x + side * r * 0.36, y - r * 0.08, r * 0.2, '#fff6b0')
      p.oval(x + side * r * 0.36, y - r * 0.08, r * 0.07, r * 0.17, '#1b1512')
    } else p.arc(x + side * r * 0.36, y - r * 0.12, r * 0.17, 0.2, Math.PI - 0.2, ink, Math.max(1.3, r * 0.09))
    p.line([x + side * r * 0.4, y + r * 0.26, x + side * r * 0.95, y + r * 0.2], ink, 1)
  }
  p.poly([x - r * 0.1, y + r * 0.14, x + r * 0.1, y + r * 0.14, x, y + r * 0.27], '#e58a8a')
}

export default define({
  id: 'quiet-cats',
  bg: '#34424f',
  text: {
    en: {
      title: 'Quiet Cats',
      how: ['Lift the cushions, but do not wake the cats.', 'A number counts the cats around it. Hold a cushion to mark a cat.'],
      options: ['Small', 'Medium', 'Large'],
      cats: 'Cats',
      woke: 'You woke a cat!',
      quiet: 'All asleep!',
      lift: 'Lift',
      mark: 'Mark',
      closed: 'cushion',
      marked: 'marked',
      empty: 'nobody near',
      near: 'near',
    },
    vi: {
      title: 'Đừng Đánh Thức Mèo',
      how: ['Nhấc các tấm đệm, nhưng đừng làm mèo tỉnh giấc.', 'Con số đếm số mèo xung quanh. Giữ lâu một tấm đệm để đánh dấu.'],
      options: ['Nhỏ', 'Vừa', 'Lớn'],
      cats: 'Mèo',
      woke: 'Mèo tỉnh giấc rồi!',
      quiet: 'Mèo vẫn ngủ ngon!',
      lift: 'Nhấc',
      mark: 'Đánh dấu',
      closed: 'tấm đệm',
      marked: 'đã đánh dấu',
      empty: 'không có mèo gần',
      near: 'ở gần',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(ctx.option)
    const cell = Math.min(344 / s.cols, 480 / s.rows)
    const grid = new Grid(s.cols, s.rows, (W - s.cols * cell) / 2, 22 + (480 - s.rows * cell) / 2, cell)
    const pop = new Map<number, number>()
    let marking = false
    let time = 0
    let held = -1
    let long = false
    let woken = -1
    let tip = -1
    const hud = () => ctx.hud([t.cats, s.cats - s.flag.filter(Boolean).length], [word(lang, 'time'), Math.floor(time)])
    hud()
    const describe = (i: number) => (s.flag[i] ? t.marked : !s.open[i] ? t.closed : count(s, i) ? `${count(s, i)} ${t.near}` : t.empty)

    const mark = (i: number) => {
      if (s.open[i] || !s.laid) return
      s.flag[i] = !s.flag[i]
      sfx.pick()
      hud()
      ctx.say(describe(i))
    }
    const lift = (cells: number[]) => {
      const opened: number[] = []
      for (const i of cells) opened.push(...reveal(s, i))
      if (!opened.length) return
      const cats = opened.find((i) => s.cat[i])
      opened.forEach((i, n) => {
        pop.set(i, 1)
        ctx.after(Math.min(n * 12, 400), () => fx.tween(140, (k) => pop.set(i, 1 - k), () => pop.delete(i)))
      })
      if (cats !== undefined) {
        woken = cats
        s.cat.forEach((c, i) => c && (s.open[i] = true))
        fx.shake(5)
        sfx.tone(620, 260, { type: 'sawtooth', vol: 0.25, slide: 380 })
        return ctx.end({ won: false, title: t.woke, delay: 1500 })
      }
      sfx.good(Math.min(8, opened.length))
      ctx.say(describe(cells[0]!))
      if (won(s)) ctx.end({ won: true, title: t.quiet, lines: [`${t.options[ctx.option]} · ${word(lang, 'time')} ${Math.floor(time)}`], delay: 1200 })
    }
    const press = (i: number) => {
      if (i < 0) return
      tip = -1
      if (!s.laid) lay(s, i, rng)
      if (s.open[i]) {
        // A number whose cats are all marked opens the rest around it.
        const near = ring(i, s.cols, s.rows)
        if (count(s, i) && near.filter((c) => s.flag[c]).length === count(s, i)) lift(near.filter((c) => !s.flag[c] && !s.open[c]))
        return
      }
      if (marking) return mark(i)
      if (!s.flag[i]) lift([i])
    }
    const buttons = new Buttons()
      .add(t.lift, 18, 540, 100, () => ((marking = false), sfx.tap()), { on: () => !marking })
      .add(t.mark, 126, 540, 108, () => ((marking = true), sfx.tap()), { on: () => marking })
      .add(word(lang, 'hint'), 242, 540, 100, () => {
        const { safe, cats } = deduce(s)
        tip = [...safe].find((i) => !s.flag[i]) ?? [...cats].find((i) => !s.flag[i]) ?? [...safe][0] ?? -1
        if (tip >= 0) sfx.pick()
      }, { key: 'h', off: () => !s.laid })

    return {
      state: s,
      update(dt) {
        if (!s.laid) return
        const before = Math.floor(time)
        time += dt
        if (Math.floor(time) !== before) hud()
      },
      down(x, y) {
        grid.cursor.hide()
        long = false
        const i = (held = grid.at(x, y))
        if (i < 0) return
        ctx.after(380, () => {
          if (held !== i || long) return
          long = true
          mark(i)
          ctx.wake()
        })
      },
      move(x, y) {
        if (grid.at(x, y) !== held) held = -1
      },
      up: () => void (held = -1),
      tap(x, y) {
        if (!long && !buttons.tap(x, y)) press(grid.at(x, y))
      },
      key(key) {
        if (grid.cursor.key(key)) return ctx.say(describe(grid.here)), true
        if (key === 'ok') return press(grid.here), true
        if (key === 'm' || key === 'f') return mark(grid.here), true
        return buttons.key(key)
      },
      draw(p) {
        p.still('room', (q) => {
          q.sky('#5a6f80', '#34424f')
          q.rect(grid.x - 8, grid.y - 4, s.cols * cell + 16, s.rows * cell + 16, '#1c252d', 16)
          q.rect(grid.x - 8, grid.y - 8, s.cols * cell + 16, s.rows * cell + 16, '#a67c55', 16)
          for (let i = 0; i < s.cols * s.rows; i++) q.rect(grid.left(i) + 0.5, grid.top(i) + 0.5, cell - 1, cell - 1, (i % s.cols + Math.floor(i / s.cols)) % 2 ? '#ecdcc0' : '#f3e6ce', 3)
        })
        for (let i = 0; i < s.open.length; i++) {
          const [x, y] = [grid.cx(i), grid.cy(i)]
          const grow = pop.get(i) ?? 0
          if (s.open[i]) {
            if (s.cat[i]) {
              if (i === woken) p.rect(grid.left(i) + 1, grid.top(i) + 1, cell - 2, cell - 2, '#f3a59c', 4)
              cat(p, x, y + 1, cell * 0.4, i, i === woken)
            } else if (count(s, i)) p.text(count(s, i), x, y, cell * 0.56, INK[count(s, i)]!)
          }
          if (!s.open[i] || grow > 0) {
            const hue = HUES[(i % s.cols + Math.floor(i / s.cols)) % 2 ? 6 : 3]!
            const k = s.open[i] ? grow : 1
            p.fade(k, () =>
              p.at(x, y, () => {
                p.tile(-cell / 2 + 1.5, -cell / 2 + 1, cell - 3, cell - 5, hue, cell * 0.24, 3)
                p.circle(0, -1, cell * 0.07, hue.edge)
                if (s.flag[i]) {
                  p.circle(0, -1, cell * 0.36, '#fff8ea')
                  cat(p, 0, 0, cell * 0.25, 0, false)
                }
              }, 0, s.open[i] ? 1 + (1 - easeBack(k)) * 0.3 : 1),
            )
          }
          if (tip === i) p.frame(grid.left(i), grid.top(i), cell, cell, '#ffffff', 4, 9)
        }
        grid.draw(p)
        buttons.draw(p)
      },
    }
  },
})
