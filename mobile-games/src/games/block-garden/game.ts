import { clamp, define, H, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { fits, fullLines, N, place, start, stuck, type Piece } from './rules.ts'

const CELL = 40
const X = 20
const Y = 58
const HAND_Y = 500
/** The held piece floats above the finger so it can be seen. */
const LIFT = 78

export default define({
  id: 'block-garden',
  bg: '#0e2a22',
  text: {
    en: {
      title: 'Block Garden',
      how: ['Drag the pieces onto the bed.', 'Fill a row or a column to clear it.'],
      placed: 'Placed.',
      cleared: 'lines cleared.',
      picked: 'Piece picked up',
    },
    vi: {
      title: 'Vườn Xếp Khối',
      how: ['Kéo các khối vào luống đất.', 'Lấp đầy một hàng hoặc một cột để thu hoạch.'],
      placed: 'Đã đặt.',
      cleared: 'hàng được thu hoạch.',
      picked: 'Đã cầm khối',
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(rng)
    /** The piece in hand and where its top-left corner is on the stage. */
    let held = -1
    let hx = 0
    let hy = 0
    /** Picked with a tap or a key: it stays up until placed. */
    let sticky = false
    let slot = 0
    let keys = false
    const popped = new Map<number, { k: number; hue: number }>()

    const slotX = (i: number) => 60 + i * 120
    const gridX = () => Math.round((hx - X) / CELL)
    const gridY = () => Math.round((hy - Y) / CELL)
    const hud = () => ctx.hud([word(lang, 'score'), s.score], [word(lang, 'best'), Math.max(ctx.best, s.score)])
    hud()

    const pickUp = (i: number, stick: boolean) => {
      const piece = s.hand[i]
      if (!piece) return
      held = i
      slot = i
      sticky = stick
      if (stick) {
        hx = X + Math.floor((N - piece.w) / 2) * CELL
        hy = Y + Math.floor((N - piece.h) / 2) * CELL
        ctx.say(`${t.picked} ${piece.w} × ${piece.h}`)
      }
      sfx.pick()
    }

    const follow = (x: number, y: number) => {
      const piece = s.hand[held]
      if (!piece) return
      hx = x - (piece.w * CELL) / 2
      hy = y - LIFT - (piece.h * CELL) / 2
    }

    const drop = () => {
      const piece = s.hand[held]
      if (!piece) return
      const x = gridX()
      const y = gridY()
      const before = [...s.board]
      const done = place(s, held, x, y, rng)
      if (!done) {
        if (sticky) sfx.bad()
        else held = -1
        return
      }
      held = -1
      const mid = [X + (x + piece.w / 2) * CELL, Y + (y + piece.h / 2) * CELL] as const
      if (done.cleared.length) {
        sfx.good(s.streak * 2)
        for (const cell of new Set(done.cleared.flat())) {
          const hue = before[cell]! >= 0 ? before[cell]! : piece.hue
          const pop = { k: 0, hue }
          popped.set(cell, pop)
          fx.tween(320, (k) => (pop.k = k), () => popped.delete(cell))
          fx.burst(X + ((cell % N) + 0.5) * CELL, Y + (Math.floor(cell / N) + 0.5) * CELL, HUES[hue]!.light, 3, 90)
        }
        fx.note(`+${done.gained}`, mid[0], mid[1], '#ffffff', 28)
        ctx.say(`${t.placed} ${done.cleared.length} ${t.cleared} ${word(lang, 'score')} ${s.score}`)
      } else {
        sfx.drop()
        ctx.say(`${t.placed} ${word(lang, 'score')} ${s.score}`)
      }
      hud()
      if (stuck(s)) ctx.end({ score: s.score, delay: 1100 })
    }

    /** A bed tile with a flower, one flower per colour. */
    const bloom = (p: Pen, x: number, y: number, size: number, hue: number) => {
      const h = HUES[hue]!
      p.tile(x + 1, y + 1, size - 2, size - 5, h, size * 0.2, size * 0.08)
      const cx = x + size / 2
      const cy = y + size / 2 - 1
      const petals = 4 + (hue % 4)
      for (let i = 0; i < petals; i++) {
        const a = (i / petals) * Math.PI * 2 - Math.PI / 2
        p.circle(cx + Math.cos(a) * size * 0.15, cy + Math.sin(a) * size * 0.15, size * 0.1, h.light)
      }
      p.circle(cx, cy, size * 0.085, h.edge)
    }
    const drawPiece = (p: Pen, piece: Piece, x: number, y: number, size: number) => {
      for (const [cx, cy] of piece.cells) bloom(p, x + cx * size, y + cy * size, size, piece.hue)
    }

    return {
      state: s,
      down(x, y) {
        keys = false
        if (held >= 0 && sticky) return
        if (y > HAND_Y - 70) pickUp(clamp(Math.floor(x / 120), 0, 2), false)
        if (held >= 0) follow(x, y)
      },
      move(x, y) {
        if (held >= 0 && !sticky) follow(x, y)
      },
      up(x, y, _finger, cancelled) {
        if (held < 0 || sticky) return
        if (cancelled) held = -1
        // Let go where it was picked up: a tap. The piece waits for a tap on the bed (no dragging needed).
        else if (y > HAND_Y - 70) pickUp(held, true)
        else {
          follow(x, y)
          drop()
        }
      },
      tap(x, y) {
        if (held < 0 || !sticky) return
        const piece = s.hand[held]!
        if (y > HAND_Y - 70) {
          const i = clamp(Math.floor(x / 120), 0, 2)
          if (i !== held && s.hand[i]) pickUp(i, true)
          else if (!keys) sticky = true
          return
        }
        hx = X + clamp(Math.floor((x - X) / CELL - (piece.w - 1) / 2 + 0.01), 0, N - piece.w) * CELL
        hy = Y + clamp(Math.floor((y - Y) / CELL - (piece.h - 1) / 2 + 0.01), 0, N - piece.h) * CELL
        drop()
      },
      key(key) {
        keys = true
        if (held < 0) {
          if (key === 'left' || key === 'right') {
            for (let i = 0; i < 3; i++) {
              slot = (slot + (key === 'left' ? 2 : 1)) % 3
              if (s.hand[slot]) break
            }
          } else if (key === 'ok') {
            if (!s.hand[slot]) slot = s.hand.findIndex(Boolean)
            pickUp(slot, true)
          } else return '123'.includes(key) && (pickUp(Number(key) - 1, true), true)
          return true
        }
        const piece = s.hand[held]!
        if (key === 'left') hx -= CELL
        else if (key === 'right') hx += CELL
        else if (key === 'up') hy -= CELL
        else if (key === 'down') hy += CELL
        else if (key === 'ok') drop()
        else if (key === 'back') held = -1
        else return false
        hx = clamp(hx, X, X + (N - piece.w) * CELL)
        hy = clamp(hy, Y, Y + (N - piece.h) * CELL)
        return true
      },
      draw(p) {
        p.still('bed', (q) => {
          q.sky('#17463a', '#0e2a22')
          const r = new Rng(7)
          for (let i = 0; i < 26; i++) {
            const x = r.range(0, W)
            const y = r.next() < 0.5 ? r.range(0, 50) : r.range(400, H)
            q.at(x, y, () => {
              q.oval(0, 0, 5, 16, '#1d5545')
              q.line([0, 15, 0, -13], '#174639', 1.5)
            }, r.range(-1.4, 1.4))
          }
          q.rect(X - 10, Y - 6, N * CELL + 20, N * CELL + 20, '#2a1c13', 18)
          q.rect(X - 10, Y - 10, N * CELL + 20, N * CELL + 20, '#5b4030', 18)
          q.rect(X - 4, Y - 4, N * CELL + 8, N * CELL + 8, '#2f2017', 12)
          for (let i = 0; i < N * N; i++) {
            q.rect(X + (i % N) * CELL + 2, Y + Math.floor(i / N) * CELL + 2, CELL - 4, CELL - 4, '#3f2c20', 8)
          }
          q.rect(10, HAND_Y - 66, 340, 136, '#0b211a', 20)
          q.rect(10, HAND_Y - 70, 340, 136, '#24604f', 20)
          for (let i = 0; i < 3; i++) q.rect(slotX(i) - 53, HAND_Y - 60, 106, 116, '#1b4c3e', 14)
        })

        const piece = held >= 0 ? s.hand[held] : null
        const gx = gridX()
        const gy = gridY()
        const ok = piece && fits(s.board, piece, gx, gy)
        let glow = new Set<number>()
        if (piece && ok) {
          const next = [...s.board]
          for (const [cx, cy] of piece.cells) next[(gy + cy) * N + gx + cx] = piece.hue
          glow = new Set(fullLines(next).flat())
        }
        s.board.forEach((hue, i) => {
          const x = X + (i % N) * CELL
          const y = Y + Math.floor(i / N) * CELL
          if (hue >= 0) bloom(p, x, y, CELL, hue)
          if (glow.has(i)) p.rect(x + 1, y + 1, CELL - 2, CELL - 3, 'rgb(255 255 255 / 0.35)', 8)
        })
        for (const [i, pop] of popped) {
          const x = X + ((i % N) + 0.5) * CELL
          const y = Y + (Math.floor(i / N) + 0.5) * CELL
          p.fade(1 - pop.k, () => p.at(x, y, () => bloom(p, -CELL / 2, -CELL / 2, CELL, pop.hue), pop.k * 0.6, 1 + pop.k * 0.35))
        }

        s.hand.forEach((h, i) => {
          if (keys && held < 0 && i === slot) p.frame(slotX(i) - 53, HAND_Y - 60, 106, 116, '#ffffff', 2.5, 14)
          if (!h || i === held) return
          const size = Math.min(28, 98 / Math.max(h.w, h.h))
          drawPiece(p, h, slotX(i) - (h.w * size) / 2, HAND_Y - (h.h * size) / 2, size)
        })
        if (piece) {
          if (ok) p.fade(0.45, () => drawPiece(p, piece, X + gx * CELL, Y + gy * CELL, CELL))
          p.fade(ok || !sticky ? 0.95 : 0.55, () => drawPiece(p, piece, hx, hy - (sticky ? 6 : 0), CELL))
        }
      },
    }
  },
})
