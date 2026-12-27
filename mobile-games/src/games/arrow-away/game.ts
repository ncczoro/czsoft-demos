import { Buttons, define, easeInOut, Grid, HUES, W, word, type Pen } from '../../engine/index.ts'
import { blocker, make, send, STEP, type Arrow } from './rules.ts'

export default define({
  id: 'arrow-away',
  bg: '#13202c',
  levels: true,
  text: {
    en: {
      title: 'Arrow Away',
      how: ['Tap an arrow to send it off the board.', 'It needs a clear road ahead. Three bumps end the level.'],
      hearts: 'Hearts',
      left: 'Arrows',
      dirs: ['up', 'right', 'down', 'left'],
      free: 'clear road',
      blocked: 'blocked',
      none: 'no arrow',
    },
    vi: {
      title: 'Gỡ Mũi Tên',
      how: ['Chạm mũi tên để nó bay khỏi bảng.', 'Đường phía trước phải trống. Va ba lần là thua.'],
      hearts: 'Tim',
      left: 'Mũi tên',
      dirs: ['lên', 'sang phải', 'xuống', 'sang trái'],
      free: 'đường trống',
      blocked: 'bị chặn',
      none: 'không có mũi tên',
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    const s = make(ctx.level)
    const cell = Math.min(332 / s.cols, 500 / s.rows)
    const grid = new Grid(s.cols, s.rows, (W - s.cols * cell) / 2, 30 + (500 - s.rows * cell) / 2, cell)
    const hues = s.arrows.map((_, i) => HUES[(i * 5 + ctx.level) % 8]!)
    /** How far along its road an arrow is drawn, in cells. */
    const slide = new Map<Arrow, number>()
    let red: Arrow | null = null
    let tip: Arrow | null = null
    const left = () => s.arrows.filter((a) => !a.gone).length
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [t.left, left()], [t.hearts, '♥'.repeat(Math.max(0, s.hearts)) || '0'])
    hud()

    const go = (arrow: Arrow | undefined) => {
      if (!arrow || arrow.gone || slide.has(arrow)) return
      tip = null
      const hit = send(s, arrow)
      hud()
      if (hit) {
        const head = arrow.cells.at(-1)!
        const [dx, dy] = STEP[arrow.dir]!
        let gap = 0
        for (let c = head + dx + dy * s.cols; !hit.cells.includes(c); c += dx + dy * s.cols) gap++
        red = arrow
        sfx.bad()
        fx.shake(4)
        fx.tween(260, (k) => slide.set(arrow, Math.sin(k * Math.PI) * (gap + 0.25)), () => {
          slide.delete(arrow)
          red = null
        })
        ctx.say(`${t.blocked}. ${t.hearts} ${s.hearts}`)
        if (s.hearts <= 0) ctx.end({ won: false, title: word(lang, 'lost'), lines: [`${t.left} ${left()}`], delay: 900 })
        return
      }
      sfx.good((s.arrows.length - left()) % 10)
      const far = Math.max(s.cols, s.rows) + arrow.cells.length + 2
      fx.tween(220 + far * 22, (k) => slide.set(arrow, easeInOut(k * 0.5) * 2 * far), () => slide.delete(arrow))
      ctx.say(`${t.left} ${left()}`)
      if (!left()) ctx.end({ won: true, next: true, title: word(lang, 'solved'), delay: 900 })
    }
    const on = (c: number) => s.arrows.find((a) => !a.gone && a.cells.includes(c))
    const buttons = new Buttons().add(word(lang, 'hint'), 120, 576, 120, () => {
      tip = s.arrows.find((a) => !a.gone && !blocker(s, a)) ?? null
      sfx.pick()
    }, { key: 'h' })

    const draw = (p: Pen, arrow: Arrow, i: number) => {
      const hue = hues[i]!
      const far = slide.get(arrow) ?? 0
      const [dx, dy] = STEP[arrow.dir]!
      const points = arrow.cells.map((c) => [grid.cx(c), grid.cy(c)] as const)
      const [hx, hy] = points.at(-1)!
      points.push([hx + dx * cell * (far + 0.12), hy + dy * cell * (far + 0.12)])
      // The body follows its own bends: walk back from the head by the arrow's length.
      let rest = (arrow.cells.length - 1 + 0.12) * cell
      const line: number[] = [...points.at(-1)!]
      for (let n = points.length - 1; n > 0 && rest > 0; n--) {
        const [ax, ay] = points[n]!
        const [bx, by] = points[n - 1]!
        const d = Math.hypot(ax - bx, ay - by) || 1
        const k = Math.min(1, rest / d)
        line.push(ax + (bx - ax) * k, ay + (by - ay) * k)
        rest -= d
      }
      const wide = cell * 0.26
      const [tx, ty] = [line[0]!, line[1]!]
      const head = (color: string, up: number) => {
        const r = cell * 0.36
        p.poly([tx + dx * r, ty + dy * r + up, tx - dx * r * 0.45 - dy * r * 0.95, ty - dy * r * 0.45 + dx * r * 0.95 + up, tx - dx * r * 0.45 + dy * r * 0.95, ty - dy * r * 0.45 - dx * r * 0.95 + up], color)
      }
      const face = red === arrow ? '#ff5a4f' : tip === arrow ? '#ffffff' : hue.face
      const low = line.map((v, n) => (n % 2 ? v + cell * 0.09 : v))
      p.line(low, red === arrow ? '#8f1f18' : hue.edge, wide)
      head(red === arrow ? '#8f1f18' : hue.edge, cell * 0.09)
      p.line(line, face, wide)
      head(face, 0)
    }

    return {
      state: s,
      tap(x, y) {
        grid.cursor.hide()
        if (buttons.tap(x, y)) return
        go(on(grid.at(x, y)))
      },
      key(key) {
        if (grid.cursor.key(key)) {
          const arrow = on(grid.here)
          ctx.say(arrow ? `${t.dirs[arrow.dir]}, ${blocker(s, arrow) ? t.blocked : t.free}` : t.none)
          return true
        }
        if (key === 'ok') return go(on(grid.here)), true
        return buttons.key(key)
      },
      draw(p) {
        p.still('board', (q) => {
          q.sky('#1d3040', '#13202c')
          q.rect(grid.x - 10, grid.y - 10, s.cols * cell + 20, s.rows * cell + 20, '#0e1822', 20)
          for (let i = 0; i < s.cols * s.rows; i++) q.circle(grid.cx(i), grid.cy(i), Math.max(1.6, cell * 0.06), '#33495c')
        })
        s.arrows.forEach((arrow, i) => {
          if (!arrow.gone || slide.has(arrow)) draw(p, arrow, i)
        })
        grid.draw(p)
        buttons.draw(p)
      },
    }
  },
})
