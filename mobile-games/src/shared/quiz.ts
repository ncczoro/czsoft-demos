import { approach, HUES, word, type Ctx, type Game, type GameText, type Pen } from '../engine/index.ts'

export interface Choice {
  /** Read out by screen readers, and shown when there is no `draw`. */
  text: string
  draw?: (p: Pen, x: number, y: number, w: number, h: number) => void
}
export interface Question {
  /** Read out first. */
  say: string
  draw(p: Pen): void
  choices: Choice[]
  answer: number
  /** Four pictures in a square instead of four lines. */
  square?: boolean
}
interface Rules {
  /** Seconds on the clock; 0 plays without one. */
  seconds: number
  /** Number of questions when there is no clock. */
  count: number
  ask(n: number, right: number): Question
  back(p: Pen): void
  accent: string
  words: { right: string; streak: string }
}
export interface QuizState {
  time: number
  asked: number
  right: number
  streak: number
  score: number
}

/** A question, four answers, and a clock: right answers in a row are worth more, wrong ones cost three seconds. */
export function quiz<T extends GameText>(ctx: Ctx<T>, rules: Rules): Game<QuizState & { answer: number }> {
  const { fx, sfx, lang } = ctx
  const s = { time: rules.seconds, asked: 0, right: 0, streak: 0, score: 0, answer: 0 }
  let q: Question
  let chosen = -1
  let focus = -1
  let bar = 1
  const hud = () =>
    ctx.hud(
      [word(lang, 'score'), s.score],
      rules.seconds ? [word(lang, 'time'), Math.max(0, Math.ceil(s.time))] : [rules.words.right, `${s.right}/${rules.count}`],
      [rules.words.streak, s.streak],
    )
  const box = (i: number): [number, number, number, number] => (q.square ? [18 + (i % 2) * 166, 316 + Math.floor(i / 2) * 146, 158, 132] : [20, 334 + i * 72, 320, 60])
  const finish = () => ctx.end({ score: s.score, title: word(lang, 'over'), lines: [`${rules.words.right} ${s.right}/${s.asked}`], delay: 500 })
  const next = () => {
    if (!rules.seconds && s.asked >= rules.count) return finish()
    chosen = -1
    q = rules.ask(s.asked, s.right)
    s.answer = q.answer
    ctx.say(`${q.say} ${q.choices.map((c, i) => `${i + 1}: ${c.text}`).join('. ')}`)
  }
  next()
  hud()
  const answer = (i: number) => {
    if (chosen >= 0 || i < 0 || i > 3) return
    chosen = i
    s.asked++
    const [x, y, w, h] = box(i)
    const ok = i === q.answer
    if (ok) {
      s.streak++
      s.right++
      const gained = 10 + Math.min(10, (s.streak - 1) * 2)
      s.score += gained
      sfx.good(s.streak)
      fx.note(`+${gained}`, x + w / 2, y - 6, '#ffffff', 22)
      fx.burst(x + w / 2, y + h / 2, '#a6f0b4', 12)
    } else {
      s.streak = 0
      s.time -= rules.seconds ? 3 : 0
      sfx.bad()
      ctx.say(q.choices[q.answer]!.text)
    }
    hud()
    ctx.after(ok ? 420 : 1500, next)
    ctx.wake(1700)
  }
  return {
    state: s,
    live: rules.seconds > 0,
    update(dt) {
      if (!rules.seconds) return
      const before = Math.ceil(s.time)
      s.time -= dt
      bar = approach(bar, Math.max(0, s.time / rules.seconds), 8, dt)
      if (Math.ceil(s.time) !== before) {
        hud()
        if (s.time < 5 && s.time > 0) sfx.tone(700, 50, { vol: 0.25 })
      }
      if (s.time <= 0) finish()
    },
    tap(x, y) {
      focus = -1
      for (let i = 0; i < 4; i++) {
        const [bx, by, w, h] = box(i)
        if (x >= bx && x <= bx + w && y >= by && y <= by + h) return answer(i)
      }
    },
    key(key) {
      if (key >= '1' && key <= '4') return answer(Number(key) - 1), true
      const step = { left: -1, right: 1, up: q.square ? -2 : -1, down: q.square ? 2 : 1 }[key]
      if (step) return (focus = focus < 0 ? 0 : (focus + step + 4) % 4), ctx.say(q.choices[focus]!.text), true
      if (key === 'ok') return answer(focus), true
      return false
    },
    draw(p) {
      p.still('quiz', rules.back)
      if (rules.seconds) {
        p.rect(20, 14, 320, 10, 'rgb(0 0 0 / 0.3)', 5)
        p.rect(20, 14, 320 * bar, 10, s.time < 10 ? '#ff7a6e' : rules.accent, 5)
      }
      q.draw(p)
      q.choices.forEach((choice, i) => {
        const [x, y, w, h] = box(i)
        const right = chosen >= 0 && i === q.answer
        const wrong = chosen === i && i !== q.answer
        p.rect(x, y + 4, w, h, 'rgb(0 0 0 / 0.35)', 14)
        p.rect(x, y, w, h, right ? HUES[2]!.face : wrong ? HUES[0]!.face : '#ffffff', 14)
        if (choice.draw) choice.draw(p, x + 10, y + 10, w - 20, h - 20)
        else {
          p.circle(x + 28, y + h / 2, 14, right || wrong ? 'rgb(255 255 255 / 0.25)' : '#e8ecf2')
          p.text(i + 1, x + 28, y + h / 2, 14, right || wrong ? '#ffffff' : '#5b6576')
          p.text(choice.text, x + (w + 24) / 2, y + h / 2, 20, right || wrong ? '#ffffff' : '#18202c', { weight: 600, max: w - 90 })
        }
        // A tick or a cross as well as the colour.
        const [mx, my] = choice.draw ? [x + w - 18, y + 18] : [x + w - 26, y + h / 2]
        if (right || wrong) p.circle(mx, my, 13, right ? HUES[2]!.edge : HUES[0]!.edge)
        if (right) p.line([mx - 6, my, mx - 1, my + 5, mx + 7, my - 5], '#ffffff', 3.5)
        if (wrong) {
          p.line([mx - 5, my - 5, mx + 5, my + 5], '#ffffff', 3.5)
          p.line([mx + 5, my - 5, mx - 5, my + 5], '#ffffff', 3.5)
        }
        if (focus === i) p.frame(x - 4, y - 4, w + 8, h + 8, '#ffd75e', 3, 17)
      })
    },
  }
}
