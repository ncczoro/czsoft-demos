import { Buttons, define, H, HUES, W, word } from '../../engine/index.ts'
import { cardBack, cardFace, rankOf, suit, suitOf } from '../../shared/cards.ts'
import { best, canHome, draw, find, fits, move, open, start, won, type State } from './rules.ts'
import { solve, type Step } from './solve.ts'

const CW = 46
const CH = 66
const colX = (i: number) => 7 + i * 50
const TOP = 18
const TABLE = 108
/** The homes are on the left, the stock under the right thumb. */
const WASTE_X = colX(5)
const STOCK_X = colX(6)

export default define({
  id: 'klondike',
  bg: '#1d5c46',
  lowest: true,
  text: {
    en: {
      title: 'Klondike Solitaire',
      how: ['Tap a card and it goes where it fits, or drag it. Tap the stock for a new card.', 'Columns go down in turning colours. Bring all four suits home, ace to king.', 'Every deal can be won.'],
      finish: 'Finish',
      stuck: 'No way found from here. Undo a few moves.',
      stock: 'Turn over a card',
      ranks: ['ace', '2', '3', '4', '5', '6', '7', '8', '9', '10', 'jack', 'queen', 'king'],
      suits: ['spades', 'hearts', 'clubs', 'diamonds'],
      of: (rank: string, suit: string) => `${rank} of ${suit}`,
    },
    vi: {
      title: 'Xếp Bài Klondike',
      how: ['Chạm vào lá bài để nó tự đến chỗ hợp lệ, hoặc kéo đi. Chạm vào chồng bài úp để lật.', 'Cột xếp giảm dần, xen kẽ đỏ đen. Đưa bốn chất về nhà, từ át đến già.', 'Ván nào cũng có thể thắng.'],
      finish: 'Hoàn tất',
      stuck: 'Chưa tìm thấy đường thắng. Hãy hoàn tác vài bước.',
      stock: 'Lật một lá bài',
      ranks: ['át', '2', '3', '4', '5', '6', '7', '8', '9', '10', 'bồi', 'đầm', 'già'],
      suits: ['bích', 'cơ', 'chuồn', 'rô'],
      of: (rank: string, suit: string) => `${rank} ${suit}`,
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    let s = start(rng)
    let past: State[] = []
    let time = 0
    let hint: Step | null = null
    let grab: { card: number; run: number[]; dx: number; dy: number; x: number; y: number; moved: boolean } | null = null
    /** Cards that are on their way, by number. */
    const flying = new Map<number, { x: number; y: number }>()
    // For the keyboard: 0 stock, 1 waste, 2 to 8 the columns, and how far up the column.
    let spot = { pile: -1, up: 0 }
    const hud = () => ctx.hud([word(lang, 'moves'), s.moves], [word(lang, 'time'), `${Math.floor(time / 60)}:${String(Math.floor(time % 60)).padStart(2, '0')}`], [word(lang, 'left'), 52 - s.home.reduce((a, b) => a + b, 0)])
    hud()
    const name = (card: number) => t.of(t.ranks[rankOf(card)]!, t.suits[suitOf(card)]!)
    /** How far apart the open cards of a column lie, so a long one still fits. */
    const fan = (i: number) => Math.min(22, (H - 78 - TABLE - CH - s.hidden[i]! * 9) / Math.max(1, s.cols[i]!.length - s.hidden[i]! - 1))
    const cardY = (i: number, at: number) => TABLE + Math.min(at, s.hidden[i]!) * 9 + Math.max(0, at - s.hidden[i]!) * fan(i)
    const place = (card: number): { x: number; y: number } => {
      const where = find(s, card)
      if (where === 'waste') return { x: WASTE_X, y: TOP }
      if (where === 'home' || where === null) return { x: colX(suitOf(card)), y: TOP }
      return { x: colX(where), y: cardY(where, s.cols[where]!.indexOf(card)) }
    }
    const keep = () => {
      past.push(structuredClone(s))
      if (past.length > 400) past.shift()
    }
    const after = () => {
      hint = null
      hud()
      if (!won(s)) return
      for (let i = 0; i < 4; i++) fx.burst(colX(i) + CW / 2, TOP + CH / 2, HUES[i]!.light, 26, 260)
      ctx.end({ won: true, score: s.moves, lines: [`${word(lang, 'moves')} ${s.moves}`], delay: 1100 })
    }
    const go = (card: number, to: number | 'home', from?: { x: number; y: number }): boolean => {
      const where = find(s, card)
      const run = typeof where === 'number' ? s.cols[where]!.slice(s.cols[where]!.indexOf(card)) : [card]
      const old = run.map((c) => from ? { x: from.x, y: from.y + run.indexOf(c) * 22 } : place(c))
      keep()
      if (!move(s, card, to)) {
        past.pop()
        return false
      }
      if (to === 'home') sfx.good(rankOf(card) % 9)
      else sfx.drop()
      ctx.say(name(card))
      run.forEach((c, i) => {
        const goal = place(c)
        flying.set(c, old[i]!)
        fx.tween(150, (k) => flying.set(c, { x: old[i]!.x + (goal.x - old[i]!.x) * k, y: old[i]!.y + (goal.y - old[i]!.y) * k }), () => flying.delete(c))
      })
      after()
      return true
    }
    const tapCard = (card: number) => {
      const to = best(s, card)
      if (to === null || !go(card, to)) sfx.bad()
    }
    const turnOver = () => {
      keep()
      if (!draw(s)) return void past.pop()
      sfx.pick()
      if (s.waste.length) ctx.say(name(s.waste.at(-1)!))
      after()
    }
    const undo = () => {
      const old = past.pop()
      if (!old) return
      s = { ...old, moves: s.moves + 1 }
      hint = null
      sfx.tap()
      hud()
    }
    const help = () => {
      const way = solve(s, 6000)
      if (!way?.length) {
        sfx.bad()
        fx.note(t.stuck, W / 2, H - 100, '#ffffff', 15)
        return ctx.say(t.stuck)
      }
      hint = way[0]!
      // Only a card that is in sight can be shown; the others are still in the stock.
      ctx.say(find(s, hint.card) === null ? t.stock : `${name(hint.card)} → ${hint.to === 'home' ? '⌂' : hint.to + 1}`)
      sfx.tap()
    }
    const finish = () => {
      const card = [...s.cols.flatMap((c) => c.slice(-1)), ...s.waste.slice(-1)].find((c) => canHome(s, c))
      if (card !== undefined) go(card, 'home')
      else if (s.stock.length || s.waste.length) turnOver()
      if (!won(s)) ctx.after(90, finish)
    }
    const buttons = new Buttons()
      .add(word(lang, 'undo'), 12, H - 58, 104, undo, { key: 'u', off: () => !past.length })
      .add(word(lang, 'hint'), 128, H - 58, 104, help, { key: 'h' })
      .add(t.finish, 244, H - 58, 104, finish, { key: 'f', off: () => !open(s) || won(s) })
    /** The open card under a point. */
    const cardAt = (x: number, y: number): number | null => {
      const i = Math.floor((x - 5) / 50)
      if (i < 0 || i > 6) return null
      if (y < TABLE - 10) return i === 5 ? (s.waste.at(-1) ?? null) : i < 4 && s.home[i] ? i * 13 + s.home[i]! - 1 : null
      const col = s.cols[i]!
      for (let at = col.length - 1; at >= s.hidden[i]!; at--) if (y >= cardY(i, at) && y <= cardY(i, at) + CH) return col[at]!
      return null
    }
    const drop = (x: number, y: number): number | 'home' | null => {
      const i = Math.max(0, Math.min(6, Math.floor((x - 5) / 50)))
      return y < TABLE - 14 ? (i < 4 ? 'home' : null) : i
    }
    const spotCard = () => {
      if (spot.pile === 1) return s.waste.at(-1) ?? null
      const col = s.cols[spot.pile - 2]
      return col?.length ? col[Math.max(s.hidden[spot.pile - 2]!, col.length - 1 - spot.up)]! : null
    }
    return {
      state: { get s() { return s } },
      down(x, y) {
        spot.pile = -1
        const card = y < H - 70 ? cardAt(x, y) : null
        if (card === null) return
        const where = find(s, card)
        const run = typeof where === 'number' ? s.cols[where]!.slice(s.cols[where]!.indexOf(card)) : [card]
        const at = place(card)
        grab = { card, run, dx: x - at.x, dy: y - at.y, x, y, moved: false }
      },
      move(x, y) {
        if (!grab) return
        if (Math.hypot(x - grab.x, y - grab.y) > 10) grab.moved = true
        if (grab.moved) Object.assign(grab, { x, y })
      },
      up(x, y, _, cancelled) {
        const g = grab
        if (!g?.moved) return
        grab = null
        const to = cancelled ? null : drop(x - g.dx + CW / 2, y - g.dy + 16)
        if (to === null || !go(g.card, to, { x: x - g.dx, y: y - g.dy })) sfx.tap()
      },
      tap(x, y) {
        const g = grab
        grab = null
        if (buttons.tap(x, y)) return
        if (x >= STOCK_X - 6 && y < TABLE - 10) turnOver()
        else if (g) tapCard(g.card)
      },
      key(key) {
        if (key === 'left' || key === 'right') {
          spot = { pile: spot.pile < 0 ? 0 : (spot.pile + (key === 'right' ? 1 : 8)) % 9, up: 0 }
          const card = spotCard()
          ctx.say(spot.pile === 0 ? t.stock : card === null ? '–' : name(card))
          return true
        }
        if (key === 'up' || key === 'down') {
          const col = s.cols[spot.pile - 2]
          if (col) spot.up = Math.max(0, Math.min(col.length - s.hidden[spot.pile - 2]! - 1, spot.up + (key === 'up' ? 1 : -1)))
          const card = spotCard()
          if (card !== null) ctx.say(name(card))
          return true
        }
        if (key === 'ok') {
          const card = spotCard()
          if (spot.pile <= 0) turnOver()
          else if (card !== null) tapCard(card)
          spot.up = 0
          return true
        }
        return buttons.key(key)
      },
      update(dt) {
        const before = Math.floor(time)
        if (!won(s)) time += dt
        if (Math.floor(time) !== before) hud()
      },
      draw(p) {
        p.still('felt', (q) => {
          q.rect(0, 0, W, H, '#1d5c46')
          q.fade(0.5, () => q.glow(W / 2, 260, 330, '#2f8161'))
          for (let i = 0; i < 4; i++) {
            q.frame(colX(i) + 1, TOP + 1, CW - 2, CH - 2, 'rgb(255 255 255 / 0.3)', 2, 5)
            suit(q, i, colX(i) + CW / 2, TOP + CH / 2, 13, 'rgb(255 255 255 / 0.22)')
          }
          for (let i = 0; i < 7; i++) q.frame(colX(i) + 1, TABLE + 1, CW - 2, CH - 2, 'rgb(255 255 255 / 0.18)', 1.5, 5)
          q.frame(STOCK_X + 1, TOP + 1, CW - 2, CH - 2, 'rgb(255 255 255 / 0.3)', 2, 5)
          q.arc(STOCK_X + CW / 2, TOP + CH / 2, 11, 0.6, 5.6, 'rgb(255 255 255 / 0.4)', 3)
        })
        const away = (card: number) => flying.has(card) || (grab?.moved && grab.run.includes(card))
        for (let i = 0; i < 4; i++) {
          let n = s.home[i]!
          while (n && away(i * 13 + n - 1)) n--
          if (n) cardFace(p, i * 13 + n - 1, colX(i), TOP, CW, CH)
        }
        const seen = s.waste.filter((c) => !away(c))
        if (seen.length) cardFace(p, seen.at(-1)!, WASTE_X, TOP, CW, CH)
        if (s.stock.length) {
          if (s.stock.length > 1) cardBack(p, STOCK_X + 1.5, TOP - 2, CW, CH)
          cardBack(p, STOCK_X, TOP, CW, CH)
          p.circle(STOCK_X + CW - 9, TOP + CH - 8, 10, '#ffffff')
          p.text(s.stock.length, STOCK_X + CW - 9, TOP + CH - 7.5, 12, '#1d5c46')
        }
        s.cols.forEach((col, i) => col.forEach((card, at) => {
          if (away(card)) return
          if (at < s.hidden[i]!) cardBack(p, colX(i), cardY(i, at), CW, CH)
          else cardFace(p, card, colX(i), cardY(i, at), CW, CH)
        }))
        if (grab?.moved) s.cols.forEach((col, i) => {
          if (fits(col, grab!.card) && !col.includes(grab!.card)) p.frame(colX(i) - 1, (col.length ? cardY(i, col.length - 1) : TABLE) - 1, CW + 2, CH + 2, '#ffe08a', 3, 6)
        })
        if (hint) {
          const hidden = find(s, hint.card) === null
          const a = hidden ? { x: STOCK_X, y: TOP } : place(hint.card)
          p.frame(a.x - 2, a.y - 2, CW + 4, CH + 4, '#ffd34d', 4, 7)
          if (!hidden) {
            const to = hint.to === 'home' ? { x: colX(suitOf(hint.card)), y: TOP } : { x: colX(hint.to), y: s.cols[hint.to]!.length ? cardY(hint.to, s.cols[hint.to]!.length - 1) : TABLE }
            p.frame(to.x - 2, to.y - 2, CW + 4, CH + 4, '#ffffff', 3, 7)
          }
        }
        if (spot.pile >= 0) {
          const card = spotCard()
          const a = spot.pile === 0 ? { x: STOCK_X, y: TOP } : card !== null ? place(card) : { x: spot.pile === 1 ? WASTE_X : colX(spot.pile - 2), y: spot.pile === 1 ? TOP : TABLE }
          p.frame(a.x - 3, a.y - 3, CW + 6, CH + 6, '#0b0f17', 5, 8)
          p.frame(a.x - 2, a.y - 2, CW + 4, CH + 4, '#ffffff', 2.5, 7)
        }
        for (const [card, at] of flying) cardFace(p, card, at.x, at.y, CW, CH)
        if (grab?.moved) grab.run.forEach((card, i) => cardFace(p, card, grab!.x - grab!.dx, grab!.y - grab!.dy - 6 + i * 22, CW, CH))
        buttons.draw(p)
      },
    }
  },
})
