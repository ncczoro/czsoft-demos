import { Buttons, define, easeOut, Grid, H, HUES, lerp, W, word, type Pen } from '../../engine/index.ts'
import { adjacent, clear, collect, COLS, fall, mix, ROWS, start, swap, swaps, type Gem } from './rules.ts'

const CELL = 48
const polygon = (n: number, turn = 0, squash = 1) =>
  Array.from({ length: n * 2 }, (_, i) => {
    const a = turn + (Math.floor(i / 2) / n) * Math.PI * 2 - Math.PI / 2
    return i % 2 ? Math.sin(a) : Math.cos(a) * squash
  })
/** One cut for each kind, so gems differ by shape as well as colour. */
const CUTS = [polygon(8, Math.PI / 8), [0, -1.05, 1.08, 0.72, 0.9, 0.95, -0.9, 0.95, -1.08, 0.72], polygon(4, Math.PI / 4).map((v) => v * 1.22), polygon(6), polygon(4, 0, 0.82).map((v) => v * 1.12)]

function drawGem(p: Pen, gem: Gem, x: number, y: number, r: number): void {
  const h = HUES[gem.kind]!
  const cut = (size: number, dy: number, color: string) => {
    if (gem.kind === 5) p.heart(x, y + dy + 1, size * 1.02, color)
    else p.poly(CUTS[gem.kind]!.map((v, i) => (i % 2 ? y + dy : x) + v * size), color)
  }
  cut(r, 3, h.edge)
  cut(r, 0, h.face)
  p.fade(0.55, () => cut(r * 0.58, -1, h.light))
  p.fade(0.5, () => cut(r * 0.36, 0, h.face))
  if (gem.power === 1) p.rect(x - r * 1.15, y - 3, r * 2.3, 6, '#ffffff', 3)
  if (gem.power === 2) p.rect(x - 3, y - r * 1.15, 6, r * 2.3, '#ffffff', 3)
  if (gem.power === 3) p.ring(x, y, r * 0.92, '#ffffff', 3.5)
}

export default define({
  id: 'gem-cascade',
  bg: '#101a33',
  levels: true,
  text: {
    en: {
      title: 'Gem Cascade',
      how: ['Swap two neighbours to line up three or more.', 'Collect the gems shown at the top before the moves run out.'],
      goals: 'To collect',
      mixed: 'No moves left: mixed',
      names: ['ruby', 'amber', 'emerald', 'sapphire', 'amethyst', 'rose quartz'],
    },
    vi: {
      title: 'Thác Đá Quý',
      how: ['Đổi chỗ hai viên cạnh nhau để xếp ba viên trở lên thẳng hàng.', 'Gom đủ đá ở phía trên trước khi hết lượt.'],
      goals: 'Cần gom',
      mixed: 'Hết nước đi: đã trộn lại',
      names: ['hồng ngọc', 'hổ phách', 'lục bảo', 'lam ngọc', 'thạch anh tím', 'thạch anh hồng'],
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(ctx.level)
    const grid = new Grid(COLS, ROWS, (W - COLS * CELL) / 2, 116, CELL)
    /** Where gems are drawn while they move, relative to their cell. */
    const shift = new Map<Gem, [number, number]>()
    let going: { gem: Gem; x: number; y: number }[] = []
    let shrink = 0
    let picked = -1
    let tip: [number, number] | null = null
    let busy = false
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [word(lang, 'moves'), s.moves], [word(lang, 'score'), s.score])
    hud()

    const slide = (a: number, b: number, ms: number, done: () => void) => {
      const [ga, gb] = [s.board[a]!, s.board[b]!]
      const dx = grid.cx(b) - grid.cx(a)
      const dy = grid.cy(b) - grid.cy(a)
      fx.tween(ms, (k) => {
        const e = 1 - easeOut(k)
        // The board already holds the new order; the gems start where they came from.
        shift.set(ga, [dx * e, dy * e])
        shift.set(gb, [-dx * e, -dy * e])
      }, () => {
        shift.clear()
        done()
      })
    }

    const cascade = (chain: number, moved: number[]) => {
      const before = [...s.board]
      const hit = clear(s.board, moved)
      if (!hit) return rested()
      going = hit.cleared.filter((c) => !hit.made.includes(c) && before[c]).map((c) => ({ gem: before[c]!, x: grid.cx(c), y: grid.cy(c) }))
      const gained = collect(s, hit, before, chain)
      sfx.good(chain * 2)
      if (going.length > 6) fx.shake(4)
      for (const g of going) fx.burst(g.x, g.y, HUES[g.gem.kind]!.light, 4, 100)
      const at = hit.cleared[hit.cleared.length >> 1]!
      fx.note(`+${gained}`, grid.cx(at), grid.cy(at), '#ffffff', 20 + Math.min(chain, 4) * 3)
      hud()
      fx.tween(170, (k) => (shrink = k), () => {
        going = []
        const rows = fall(s, rng)
        const most = Math.max(...rows.values())
        fx.tween(120 + most * 45, (k) => {
          for (const [gem, n] of rows) shift.set(gem, [0, -n * CELL * (1 - Math.min(1, k * k * (1 + (most - n) * 0.18)))])
        }, () => {
          shift.clear()
          cascade(chain + 1, [])
        })
      })
    }

    const rested = () => {
      busy = false
      const left = s.goals.filter((g) => g.left)
      if (!left.length) return ctx.end({ won: true, next: true, lines: [`${word(lang, 'moves')} ${s.moves}`], score: s.score })
      if (!s.moves) return ctx.end({ won: false, title: word(lang, 'lost'), score: s.score })
      ctx.say(`${t.goals}: ${left.map((g) => `${g.left} ${t.names[g.kind]}`).join(', ')}. ${word(lang, 'moves')} ${s.moves}`)
      if (!swaps(s.board).length) {
        mix(s, rng)
        fx.note(t.mixed, W / 2, 310, '#ffffff', 22)
        ctx.say(t.mixed)
      }
    }

    const trySwap = (a: number, b: number) => {
      if (busy) return
      picked = -1
      tip = null
      busy = true
      swap(s.board, a, b)
      sfx.pick()
      slide(a, b, 150, () => {
        const before = [...s.board]
        if (clear([...before], [a, b])) {
          s.moves--
          hud()
          cascade(1, [a, b])
        } else {
          swap(s.board, a, b)
          sfx.bad()
          slide(a, b, 150, () => (busy = false))
        }
      })
    }
    const choose = (cell: number) => {
      if (busy || cell < 0) return
      if (picked >= 0 && adjacent(picked, cell)) return trySwap(picked, cell)
      picked = picked === cell ? -1 : cell
      sfx.tap()
    }

    const buttons = new Buttons().add(word(lang, 'hint'), 120, 560, 120, () => {
      if (!busy) tip = swaps(s.board)[0] ?? null
      sfx.pick()
    }, { key: 'h' })

    let from = -1
    return {
      state: s,
      down(x, y) {
        grid.cursor.hide()
        from = grid.at(x, y)
      },
      swipe(dir) {
        const at = from >= 0 ? from : grid.cursor.shown && picked >= 0 ? picked : -1
        const to = at + { left: -1, right: 1, up: -COLS, down: COLS }[dir]
        if (at >= 0 && to >= 0 && to < COLS * ROWS && adjacent(at, to)) trySwap(at, to)
        from = -1
      },
      tap(x, y) {
        if (!buttons.tap(x, y)) choose(grid.at(x, y))
      },
      key(key) {
        if (grid.cursor.key(key)) {
          const gem = s.board[grid.here]
          if (gem) ctx.say(t.names[gem.kind]!)
          return true
        }
        if (key === 'ok') return choose(grid.here), true
        return buttons.key(key)
      },
      draw(p) {
        p.still('cave', (q) => {
          q.sky('#263a6b', '#152243', '#101a33')
          for (const [x, y, r, turn] of [[20, 96, 60, 0.3], [340, 70, 70, -0.4], [180, 40, 90, 0.1], [40, 600, 90, 0.5], [330, 590, 80, 0]]) {
            q.fade(0.06, () => q.at(x!, y!, () => q.poly(polygon(6).map((v) => v * r!), '#ffffff'), turn))
          }
          q.rect(grid.x - 6, grid.y - 6, COLS * CELL + 12, ROWS * CELL + 12, '#0b1226', 18)
          for (let i = 0; i < COLS * ROWS; i++) q.rect(grid.left(i) + 1.5, grid.top(i) + 1.5, CELL - 3, CELL - 3, (i + Math.floor(i / COLS)) % 2 ? '#1b2a50' : '#20315c', 10)
        })
        s.goals.forEach((g, i) => {
          const x = W / 2 + (i - (s.goals.length - 1) / 2) * 108
          p.rect(x - 48, 28, 96, 62, 'rgb(255 255 255 / 0.1)', 16)
          p.fade(g.left ? 1 : 0.45, () => drawGem(p, { kind: g.kind, power: 0 }, x - 22, 58, 17))
          if (g.left) p.text(g.left, x + 20, 59, 24, '#ffffff')
          else p.line([x + 10, 60, x + 18, 68, x + 32, 50], '#7ee787', 5)
        })
        p.clip(grid.x - 6, grid.y - 6, COLS * CELL + 12, ROWS * CELL + 12, 18, () => {
          s.board.forEach((gem, i) => {
            if (!gem) return
            const [dx, dy] = shift.get(gem) ?? [0, 0]
            const lift = picked === i ? 1.16 : 1
            if (picked === i || tip?.includes(i)) p.rect(grid.left(i) + 1.5, grid.top(i) + 1.5, CELL - 3, CELL - 3, 'rgb(255 255 255 / 0.22)', 10)
            drawGem(p, gem, grid.cx(i) + dx, grid.cy(i) + dy - 1, 17 * lift)
          })
          for (const g of going) p.fade(1 - shrink, () => drawGem(p, g.gem, g.x, g.y, lerp(17, 23, shrink)))
        })
        grid.draw(p, 10)
        buttons.draw(p)
        if (!s.moves && !busy) p.rect(0, 0, W, H, 'rgb(0 0 0 / 0.25)')
      },
    }
  },
})
