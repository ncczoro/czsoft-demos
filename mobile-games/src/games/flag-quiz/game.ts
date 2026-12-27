import { quiz } from '../../shared/quiz.ts'
import { define, W, type Pen } from '../../engine/index.ts'
import type { Flag } from './flags.ts'
import { ask } from './rules.ts'

/** A flag of 3 by 2 with a thin edge, so white ones show on white. */
function show(p: Pen, flag: Flag, x: number, y: number, w: number, h: number): void {
  const wide = Math.min(w, h * 1.5)
  const tall = wide / 1.5
  p.at(x + (w - wide) / 2, y + (h - tall) / 2, () => {
    p.clip(0, 0, wide, tall, wide * 0.035, () => flag.draw(p, wide, tall))
    p.frame(-1, -1, wide + 2, tall + 2, 'rgb(0 0 0 / 0.28)', 1.5, wide * 0.04)
  })
}

export default define({
  id: 'flag-quiz',
  bg: '#2c3f7a',
  text: {
    en: {
      title: 'Flag Quiz',
      how: ['Whose flag is it? Now and then you pick the flag.', 'Answers in a row score more. A wrong one costs three seconds.'],
      options: ['60 seconds', 'No clock'],
      whose: 'Whose flag is this?',
      which: 'Which flag belongs to',
      flag: 'Flag',
      right: 'Right',
      streak: 'In a row',
    },
    vi: {
      title: 'Đố Vui Quốc Kỳ',
      how: ['Đây là cờ nước nào? Đôi khi bạn chọn lá cờ.', 'Đúng liên tiếp được thêm điểm. Sai mất ba giây.'],
      options: ['60 giây', 'Không giờ'],
      whose: 'Đây là cờ nước nào?',
      which: 'Lá cờ nào là của',
      flag: 'Cờ',
      right: 'Đúng',
      streak: 'Liên tiếp',
    },
  },
  make(ctx) {
    const { t, lang, rng } = ctx
    const seen = new Set<Flag>()
    return quiz(ctx, {
      seconds: ctx.option ? 0 : 60,
      count: 20,
      accent: '#ffd75e',
      words: { right: t.right, streak: t.streak },
      ask(n) {
        const { flag, back, choices, answer } = ask(n, rng, seen)
        return {
          // Said without the answer; a flag cannot be described to someone who cannot see it without giving it away.
          say: back ? `${t.which} ${flag[lang]}?` : t.whose,
          square: back,
          choices: choices.map((f, i) => (back ? { text: `${t.flag} ${i + 1}`, draw: (p, x, y, w, h) => show(p, f, x, y, w, h) } : { text: f[lang] })),
          answer,
          draw(p) {
            p.text(back ? t.which : t.whose, W / 2, back ? 130 : 58, 18, '#d8e2ff', { weight: 500 })
            if (back) return p.text(flag[lang], W / 2, 178, 38, '#ffffff', { max: 310 })
            // A pole, and the flag on it.
            p.rect(38, 82, 8, 232, '#c9ced8', 4)
            p.circle(42, 82, 9, '#ffd75e')
            p.rect(52, 100, 270, 180, 'rgb(0 0 0 / 0.25)', 8)
            show(p, flag, 48, 94, 270, 180)
          },
        }
      },
      back(q) {
        q.sky('#6d8ff0', '#4a66c2', '#2c3f7a')
        for (const [x, y, r] of [[60, 70, 30], [92, 78, 22], [300, 40, 26], [330, 50, 20], [250, 300, 34], [288, 308, 24]]) q.fade(0.14, () => q.oval(x!, y!, r! * 1.6, r! * 0.7, '#ffffff'))
      },
    })
  },
})
