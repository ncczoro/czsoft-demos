import { Buttons, define, HUES, W, word, type Pen } from '../../engine/index.ts'
import { done, start, submit } from './rules.ts'

const CX = W / 2
const CY = 478
const R = 92

export default define({
  id: 'word-wheel',
  bg: '#3b2a52',
  levels: true,
  text: {
    en: {
      title: 'Word Wheel',
      how: ['Slide over the letters to spell a word, or tap them one by one.', 'Find every word on the board.'],
      words: 'Words',
      bonus: 'Bonus',
      again: 'Already found',
      no: 'Not in the list',
      enter: 'OK',
      letters: 'letters',
    },
    vi: {
      title: 'Vòng Chữ',
      how: ['Trượt qua các tiếng để ghép thành từ, hoặc chạm từng tiếng.', 'Tìm đủ các từ trên bảng.'],
      words: 'Từ',
      bonus: 'Thưởng',
      again: 'Đã tìm thấy',
      no: 'Không có trong danh sách',
      enter: 'Ghép',
      letters: 'tiếng',
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    const s = start(lang, ctx.level)
    const n = s.pieces.length
    let path: number[] = []
    let sliding = false
    let finger: [number, number] = [0, 0]
    let focus = -1
    let shine = -1
    let glow = 0
    const shown = new Map<number, number>()
    const spot = (i: number): [number, number] => {
      const a = (i / n) * Math.PI * 2 - Math.PI / 2
      return [CX + Math.cos(a) * R, CY + Math.sin(a) * R]
    }
    const under = (x: number, y: number) => s.pieces.findIndex((_, i) => Math.hypot(x - spot(i)[0], y - spot(i)[1]) < 34)
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [t.words, `${s.found.filter(Boolean).length}/${s.words.length}`], [t.bonus, s.extra.length])
    hud()
    const text = () => path.map((i) => s.pieces[i]).join(s.gap)

    const add = (i: number) => {
      if (i < 0) return
      // Sliding back over the piece before takes the last one off.
      if (path.at(-2) === i) return void path.pop()
      if (path.includes(i)) return
      path.push(i)
      sfx.tone(392 * 2 ** (path.length / 6), 70, { vol: 0.35 })
      ctx.say(text())
    }
    const enter = () => {
      if (path.length < 2) return void (path = [])
      const said = text()
      const got = submit(s, path)
      path = []
      hud()
      if (got === 'found') {
        const at = s.words.findIndex((w) => w.join(s.gap) === said)
        shine = at
        sfx.good(s.found.filter(Boolean).length)
        fx.tween(420, (k) => (glow = 1 - k), () => (shine = -1))
        s.words[at]!.forEach((_, i) => {
          const [x, y] = tile(at, i)
          fx.burst(x, y, '#ffe08a', 4, 80)
        })
        ctx.say(`${said}. ${s.found.filter(Boolean).length}/${s.words.length}`)
        if (done(s)) ctx.end({ won: true, next: true, title: word(lang, 'solved'), lines: [`${t.bonus} ${s.extra.length}`], delay: 1000 })
        return
      }
      const note = got === 'bonus' ? `${t.bonus}: ${said}` : got === 'again' ? t.again : t.no
      fx.note(note, CX, 338, got === 'bonus' ? '#ffe08a' : '#ffffff', 18)
      ctx.say(note)
      if (got === 'bonus') sfx.good(1)
      else sfx.bad()
    }

    /** The board: words in one or two columns, each piece in its own box. */
    const split = s.words.length > 5 ? Math.ceil(s.words.length / 2) : s.words.length
    const boxW = lang === 'en' ? 24 : 66
    const apart = boxW + 2
    const tile = (w: number, i: number): [number, number] => {
      const col = Math.floor(w / split)
      const row = w % split
      const step = Math.min(44, 262 / split)
      const left = s.words.length > split ? 19 + col * 168 : (W - (s.words[w]!.length * apart - 2)) / 2
      return [left + i * apart + boxW / 2, 46 + row * step + step / 2]
    }
    const buttons = new Buttons()
      .add(word(lang, 'hint'), 10, 588, 80, () => {
        // Shows the first hidden piece of the next word.
        const w = s.found.indexOf(false)
        const seen = shown.get(w) ?? 0
        if (seen >= s.words[w]!.length - 1) return sfx.bad()
        shown.set(w, seen + 1)
        sfx.pick()
      }, { key: 'back' })

    const piece = (p: Pen, i: number) => {
      const [x, y] = spot(i)
      const on = path.includes(i)
      p.circle(x, y + 3, 31, on ? HUES[1]!.edge : '#cfc3e2')
      p.circle(x, y, 31, on ? HUES[1]!.face : '#ffffff')
      p.text(s.pieces[i]!, x, y, lang === 'en' ? 30 : 17, on ? '#ffffff' : '#3b2a52', { weight: 800, max: 54 })
      if (focus === i) p.ring(x, y, 36, '#ffffff', 3)
    }
    return {
      state: s,
      down(x, y) {
        focus = -1
        const i = under(x, y)
        finger = [x, y]
        if (i < 0) return
        if (!path.length) sliding = true
        add(i)
      },
      move(x, y) {
        finger = [x, y]
        if (sliding) add(under(x, y))
      },
      up(_x, _y, _finger, cancelled) {
        // A slide ends the word; single taps wait for the button in the middle.
        if (sliding && path.length > 1 && !cancelled) enter()
        sliding = false
      },
      tap(x, y) {
        if (buttons.tap(x, y)) return
        if (Math.hypot(x - CX, y - CY) < 40) enter()
        else if (under(x, y) < 0) path = []
      },
      key(key) {
        if (key === 'left' || key === 'right') {
          focus = (focus + (key === 'left' ? n - 1 : 1) + (focus < 0 && key === 'left' ? 1 : 0)) % n
          return ctx.say(s.pieces[focus]!), true
        }
        if (key === 'down' && focus >= 0) return add(focus), true
        if (key === 'up') return path.pop(), true
        if (key === 'ok') {
          if (path.length > 1 || focus < 0) enter()
          else add(focus)
          return true
        }
        if (key === 'back') return path.length ? path.pop() : buttons.key(key), true
        const i = lang === 'en' ? s.pieces.findIndex((c, at) => c === key.toUpperCase() && !path.includes(at)) : -1
        if (i >= 0) return add(i), true
        return false
      },
      draw(p) {
        p.still('wheel', (q) => {
          q.sky('#6b4c93', '#4d3570', '#3b2a52')
          q.rect(10, 34, 340, 280, 'rgb(20 10 32 / 0.35)', 18)
          q.circle(CX, CY + 4, R + 44, 'rgb(20 10 32 / 0.4)')
          q.circle(CX, CY, R + 44, '#8a6bb5')
          q.circle(CX, CY, R + 40, '#a78bcf')
        })
        s.words.forEach((w, at) =>
          w.forEach((c, i) => {
            const [x, y] = tile(at, i)
            const open = s.found[at] || i < (shown.get(at) ?? 0)
            p.rect(x - boxW / 2, y - 15, boxW, 30, s.found[at] ? '#ffd76a' : 'rgb(255 255 255 / 0.2)', 6)
            if (at === shine) p.fade(glow, () => p.rect(x - boxW / 2, y - 15, boxW, 30, '#ffffff', 6))
            if (open) p.text(c, x, y, lang === 'en' ? 19 : 15, s.found[at] ? '#3b2a52' : '#ffffff', { max: boxW - 6 })
          }),
        )
        if (path.length) {
          const line = path.flatMap((i) => spot(i))
          if (sliding) line.push(...finger)
          if (line.length > 3) p.line(line, HUES[1]!.face, 9)
        }
        s.pieces.forEach((_, i) => piece(p, i))
        const ready = path.length > 1 && !sliding
        p.circle(CX, CY, 38, ready ? HUES[2]!.face : 'rgb(59 42 82 / 0.45)')
        p.text(t.enter, CX, CY, 18, '#ffffff', { max: 62 })
        const now = text()
        if (now) {
          const wide = Math.max(60, now.length * (lang === 'en' ? 19 : 15) + 24)
          p.rect(CX - wide / 2, 318, wide, 38, HUES[1]!.face, 12)
          p.text(now, CX, 337, 23, '#ffffff', { max: wide - 14, weight: 800 })
        }
        buttons.draw(p)
      },
    }
  },
})
