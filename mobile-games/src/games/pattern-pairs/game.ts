import { Cursor, define, Grid, H, W, type Pen } from '../../engine/index.ts'
import { PATTERNS } from './patterns.ts'
import { cover, flip, start, won } from './rules.ts'

export default define({
  id: 'pattern-pairs',
  bg: '#efe4d2',
  lowest: true,
  text: {
    en: {
      title: 'Pattern Pairs',
      how: ['Turn over two cards at a time and find the pairs.', 'Every pattern comes from cloth or tiles somewhere in the world.'],
      options: ['12 cards', '16 cards', '24 cards'],
      pairs: 'Pairs',
      turns: 'Turns',
      card: 'Card',
      won: 'All pairs found',
    },
    vi: {
      title: 'Hoa Văn Song Đôi',
      how: ['Mỗi lượt lật hai thẻ để tìm cặp giống nhau.', 'Mỗi hoa văn đến từ vải hoặc gạch ở một nơi trên thế giới.'],
      options: ['12 thẻ', '16 thẻ', '24 thẻ'],
      pairs: 'Cặp',
      turns: 'Lượt',
      card: 'Thẻ',
      won: 'Đã tìm đủ cặp',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(ctx.option, PATTERNS.length, rng)
    const size = Math.min(104, (W - 24) / s.cols, 456 / s.rows)
    const grid = new Grid(s.cols, s.rows, (W - s.cols * size) / 2, 40 + (470 - s.rows * size) / 2, size)
    const cursor = new Cursor(s.cols, s.rows)
    /** 0 lies face down, 1 face up. */
    const turned = s.cards.map(() => 0)
    let label = ''
    let waiting = false
    const hud = () => ctx.hud([t.pairs, `${s.found.filter(Boolean).length / 2}/${s.cards.length / 2}`], [t.turns, s.turns])
    hud()
    const turn = (i: number, to: 0 | 1) => fx.tween(190, (k) => (turned[i] = to ? k : 1 - k), () => (turned[i] = to))
    const hide = () => {
      if (!waiting) return
      waiting = false
      for (const i of s.open) turn(i, 0)
      cover(s)
    }
    const pick = (i: number) => {
      // A tap while two wrong cards are open covers them at once, so nobody has to wait.
      hide()
      const got = flip(s, i)
      if (!got) return
      const name = PATTERNS[s.cards[i]!]![lang]
      turn(i, 1)
      sfx.tone(520, 70, { type: 'sine', vol: 0.3, slide: 700 })
      ctx.say(`${t.card} ${i + 1}: ${name}`)
      hud()
      if (got === 'pair') {
        label = name
        const pair = s.cards.flatMap((k, j) => (k === s.cards[i] ? [j] : []))
        ctx.after(200, () => {
          sfx.good(s.found.filter(Boolean).length / 2)
          for (const j of pair) fx.burst(grid.cx(j), grid.cy(j), '#e8a417', 12, 140)
        })
        if (won(s)) ctx.end({ won: true, title: t.won, score: s.turns, lines: [`${t.turns} ${s.turns}`], delay: 1200 })
      } else if (got === 'miss') {
        waiting = true
        const now = s.turns
        ctx.after(1150, () => {
          if (s.turns === now) hide()
        })
      }
    }
    const back = (p: Pen, w: number) => {
      p.rect(-w / 2, -w / 2, w, w, '#28525c', 9)
      p.frame(-w / 2 + 4, -w / 2 + 4, w - 8, w - 8, '#8fc7c4', 1.8, 7)
      for (let i = 0; i < 8; i++) p.at(0, 0, () => p.oval(0, -w * 0.16, w * 0.055, w * 0.13, i % 2 ? '#e8a417' : '#8fc7c4'), (i * Math.PI) / 4)
      p.circle(0, 0, w * 0.06, '#ffffff')
    }
    return {
      state: s,
      tap(x, y) {
        cursor.hide()
        const i = grid.at(x, y)
        if (i >= 0) pick(i)
        else hide()
      },
      key(key) {
        if (cursor.key(key)) {
          const i = cursor.y * s.cols + cursor.x
          ctx.say(`${t.card} ${i + 1}${s.found[i] ? `: ${PATTERNS[s.cards[i]!]![lang]}` : ''}`)
          return true
        }
        if (key === 'ok' && cursor.shown) return pick(cursor.y * s.cols + cursor.x), true
        return false
      },
      draw(p) {
        p.still('table', (q) => {
          q.sky('#f6eee0', '#efe4d2', '#e2d3ba')
          // Warp threads.
          for (let x = 3; x < W; x += 6) q.line([x, 0, x, H], 'rgb(150 120 80 / 0.09)', 1.5)
        })
        const w = size - 9
        s.cards.forEach((kind, i) => {
          const k = turned[i]!
          const flat = ctx.reduced ? 1 : Math.max(0.03, Math.abs(Math.cos(k * Math.PI)))
          p.at(grid.cx(i), grid.cy(i), () => {
            p.rect(-w / 2 + 1, -w / 2 + 4, w, w, 'rgb(60 40 20 / 0.25)', 9)
            if (k < 0.5) return back(p, w)
            p.rect(-w / 2, -w / 2, w, w, '#ffffff', 9)
            p.clip(-w / 2 + 3, -w / 2 + 3, w - 6, w - 6, 7, () => p.at(-w / 2 + 3, -w / 2 + 3, () => PATTERNS[kind]!.draw(p), 0, (w - 6) / 60))
            if (s.found[i]) p.frame(-w / 2, -w / 2, w, w, '#1f7a4c', 3.5, 9)
          }, 0, flat, 1)
        })
        cursor.draw(p, grid.x + cursor.x * size + 5, grid.y + cursor.y * size + 5, size - 10, size - 10, 9)
        if (!label) return
        p.rect(24, 548, W - 48, 52, '#ffffff', 16)
        p.text(label, W / 2, 574.5, 17, '#28525c', { max: W - 76 })
      },
    }
  },
})
