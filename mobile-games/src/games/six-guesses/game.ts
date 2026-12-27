import { define, today, W } from '../../engine/index.ts'
import { any, check, daily, known, LENGTH, plain, TRIES } from './rules.ts'

const ROWS = ['QWERTYUIOP', 'ASDFGHJKL', '<ZXCVBNM>']
const KEY_W = 34
const KEY_H = 50
const KEYS_Y = 462
const COLORS = ['#3a4150', '#b9811f', '#2f8f4e']

export default define({
  id: 'six-guesses',
  bg: '#141923',
  text: {
    en: {
      title: 'Six Guesses',
      how: ['Find the five-letter word in six tries.', 'Green with a line: right place. Amber with a corner: in the word, but elsewhere.'],
      options: ['Word of the day', 'Any word'],
      tries: 'Tries',
      day: 'Day',
      marks: ['no', 'elsewhere', 'right'],
      word: 'The word was',
      again: 'A new word tomorrow',
      short: 'Five letters, please',
    },
    vi: {
      title: 'Sáu Lượt Đoán',
      how: ['Tìm từ có năm chữ cái trong sáu lượt. Gõ không dấu, không cách: cà phê là CAPHE.', 'Xanh có gạch dưới: đúng chỗ. Cam có góc: có trong từ nhưng sai chỗ.'],
      options: ['Từ hôm nay', 'Từ bất kỳ'],
      tries: 'Lượt',
      day: 'Ngày',
      marks: ['không có', 'sai chỗ', 'đúng'],
      word: 'Đáp án là',
      again: 'Mai có từ mới',
      short: 'Cần đủ năm chữ cái',
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    const day = today()
    const isDaily = ctx.option === 0
    const answer = isDaily ? daily(lang, day) : any(lang, ctx.rng)
    const key = plain(answer)
    const slot = `daily-${lang}`
    const s = { guesses: [] as string[], typing: '', answer: key }
    // Today's guesses are kept, so closing the game does not give a second chance.
    if (isDaily) {
      const [kept = '', ...guesses] = ctx.load(slot, '').split(' ')
      if (kept === String(day)) s.guesses = guesses.filter((g) => g.length === LENGTH)
    }
    let flip = 1
    let nudge = 0
    const hud = () => ctx.hud(isDaily ? [t.day, day % 10_000] : [t.options[1]!, '∞'], [t.tries, `${Math.min(TRIES, s.guesses.length)}/${TRIES}`])
    hud()
    const over = () => s.guesses.at(-1) === key || s.guesses.length >= TRIES
    const close = (delay: number) => {
      const won = s.guesses.at(-1) === key
      ctx.end({ won, title: won ? answer.toUpperCase() : `${t.word} ${answer.toUpperCase()}`, lines: [`${t.tries} ${s.guesses.length}/${TRIES}`, ...(isDaily ? [t.again] : [])], delay })
    }
    if (over()) ctx.after(50, () => close(500))

    const type = (c: string) => {
      if (over() || flip < 1) return
      if (c === '<') s.typing = s.typing.slice(0, -1)
      else if (c === '>') {
        if (s.typing.length < LENGTH) {
          sfx.bad()
          fx.note(t.short, W / 2, 440, '#ffffff', 17)
          fx.tween(260, (k) => (nudge = Math.sin(k * 19) * (1 - k) * 6))
          return
        }
        s.guesses.push(s.typing)
        const marks = check(key, s.typing)
        ctx.say([...s.typing].map((l, i) => `${l} ${t.marks[marks[i]!]}`).join(', '))
        s.typing = ''
        if (isDaily) ctx.save(slot, [day, ...s.guesses].join(' '))
        hud()
        marks.forEach((m, i) => sfx.tone([220, 392, 587][m]!, 90, { vol: 0.35, at: sfx.now + i * 0.13 }))
        fx.tween(680, (k) => (flip = k), () => {
          flip = 1
          if (!over()) return
          if (s.guesses.at(-1) === key) for (let i = 0; i < LENGTH; i++) fx.burst(66 + i * 57, 40 + (s.guesses.length - 1) * 66, '#a6f0b4', 8)
          close(1100)
        })
        return
      } else if (s.typing.length < LENGTH) s.typing += c
      else return
      sfx.tap()
    }
    const keyAt = (row: number, i: number): [number, number, number] => {
      const keys = ROWS[row]!
      const wide = row === 2 ? 48 : KEY_W
      const total = row === 2 ? 7 * KEY_W + 2 * 48 : keys.length * KEY_W
      let x = (W - total) / 2 + i * KEY_W
      if (row === 2 && i > 0) x += 14
      return [x, KEYS_Y + row * (KEY_H + 6), row === 2 && (i === 0 || i === keys.length - 1) ? wide : KEY_W]
    }
    return {
      state: s,
      down(x, y) {
        ROWS.forEach((keys, row) =>
          [...keys].forEach((c, i) => {
            const [kx, ky, kw] = keyAt(row, i)
            if (x >= kx && x < kx + kw && y >= ky && y < ky + KEY_H + 5) type(c)
          }),
        )
      },
      key(k) {
        if (k === 'ok') return type('>'), true
        if (k === 'back') return type('<'), true
        if (/^[a-z]$/.test(k)) return type(k.toUpperCase()), true
        return false
      },
      draw(p) {
        p.still('page', (q) => q.sky('#273040', '#141923'))
        for (let row = 0; row < TRIES; row++) {
          const guess = s.guesses[row]
          const marks = guess && check(key, guess)
          const last = row === s.guesses.length - 1
          for (let i = 0; i < LENGTH; i++) {
            const x = 38 + i * 57 + (row === s.guesses.length ? nudge : 0)
            const y = 14 + row * 70
            const k = last ? Math.max(0, Math.min(1, flip * 3 - i * 0.5)) : 1
            const letter = guess?.[i] ?? (row === s.guesses.length ? s.typing[i] : undefined)
            const mark = marks && k > 0.5 ? marks[i]! : -1
            p.at(x + 26, y + 31, () => {
              if (mark >= 0) {
                p.rect(-26, -31, 52, 62, COLORS[mark]!, 9)
                if (mark === 2) p.rect(-16, 21, 32, 4, '#c9f5d2', 2)
                if (mark === 1) p.poly([10, -31, 26, -31, 26, -15], '#ffe2a3')
              } else {
                p.rect(-26, -31, 52, 62, '#1c2432', 9)
                p.frame(-26, -31, 52, 62, letter ? '#8391a8' : '#3a4558', 2, 9)
              }
              if (letter) p.text(letter, 0, 0, 34, '#ffffff', { weight: 800 })
            }, 0, 1, Math.max(0.05, Math.abs(1 - 2 * k) || 1))
          }
        }
        const seen = known(key, flip < 1 ? s.guesses.slice(0, -1) : s.guesses)
        ROWS.forEach((keys, row) =>
          [...keys].forEach((c, i) => {
            const [x, y, w] = keyAt(row, i)
            const mark = seen.get(c)
            p.rect(x + 1.5, y + 3, w - 3, KEY_H, '#0a0d13', 7)
            p.rect(x + 1.5, y, w - 3, KEY_H, mark === undefined ? '#66748c' : mark === 0 ? '#262c38' : COLORS[mark]!, 7)
            const cx = x + w / 2
            const cy = y + KEY_H / 2
            if (c === '>') p.line([cx + 9, cy - 8, cx + 9, cy + 3, cx - 9, cy + 3, cx - 4, cy - 2, cx - 9, cy + 3, cx - 4, cy + 8], '#ffffff', 2.5)
            else if (c === '<') {
              p.line([cx - 12, cy, cx - 5, cy - 8, cx + 11, cy - 8, cx + 11, cy + 8, cx - 5, cy + 8], '#ffffff', 2.2, true)
              p.line([cx - 1, cy - 3.5, cx + 6, cy + 3.5], '#ffffff', 2.2)
              p.line([cx + 6, cy - 3.5, cx - 1, cy + 3.5], '#ffffff', 2.2)
            } else p.text(c, cx, cy, 19, mark === 0 ? '#8b94a5' : '#ffffff')
            if (mark === 2) p.rect(cx - 8, y + KEY_H - 8, 16, 3, '#c9f5d2', 1.5)
            if (mark === 1) p.poly([x + w - 12, y, x + w - 1.5, y, x + w - 1.5, y + 10], '#ffe2a3')
          }),
        )
      },
    }
  },
})
