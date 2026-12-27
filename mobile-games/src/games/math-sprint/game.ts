import { quiz } from '../../shared/quiz.ts'
import { define, H, Rng, W, type Pen } from '../../engine/index.ts'
import { ask } from './rules.ts'

/** Right answers for one lap of the track. */
const LAP = 10

export default define({
  id: 'math-sprint',
  bg: '#2b5a34',
  text: {
    en: {
      title: 'Math Sprint',
      how: ['Pick the answer. Every right one moves the rabbit forward.', 'Answers in a row score more. A wrong one costs three seconds.', 'The sums grow as you get better.'],
      options: ['Plus and minus', 'Times and divide', 'A bit of both'],
      lap: 'Lap',
      right: 'Right',
      streak: 'In a row',
    },
    vi: {
      title: 'Tính Nhanh Như Thỏ',
      how: ['Chọn đáp số. Mỗi câu đúng đưa chú thỏ tiến lên.', 'Đúng liên tiếp được thêm điểm. Sai mất ba giây.', 'Bạn càng giỏi, phép tính càng khó.'],
      options: ['Cộng và trừ', 'Nhân và chia', 'Trộn cả hai'],
      lap: 'Vòng',
      right: 'Đúng',
      streak: 'Liên tiếp',
    },
  },
  make(ctx) {
    const { t, rng } = ctx
    let last = ''
    const rabbit = (p: Pen, x: number, y: number) => p.at(x, y, () => {
      p.oval(0, 15, 17, 4, 'rgb(0 0 0 / 0.22)')
      p.circle(-17, 3, 5.5, '#ffffff')
      p.oval(-3, 3, 15, 10.5, '#f3ece2')
      p.oval(9, -21, 3.8, 12, '#e6d8c8', 0.2)
      p.oval(3, -20, 3.8, 12, '#f3ece2', -0.15)
      p.circle(9, -6, 9.5, '#f3ece2')
      p.circle(12.5, -7.5, 2, '#2a2320')
      p.circle(18, -4.5, 1.9, '#e58c94')
      p.oval(-7, 13, 7, 3.4, '#ffffff')
      p.oval(8, 13, 6, 3, '#ffffff')
    })
    return quiz(ctx, {
      seconds: 60,
      count: 0,
      accent: '#ffe07a',
      words: { right: t.right, streak: t.streak },
      ask(_, right) {
        const q = ask(right, ctx.option, rng, last)
        last = q.text
        return {
          say: q.text,
          choices: q.choices.map((n) => ({ text: String(n) })),
          answer: q.at,
          draw(p) {
            // The rabbit runs past ten posts, then a new lap begins.
            const at = right % LAP
            p.text(`${t.lap} ${1 + Math.floor(right / LAP)}`, 22, 48, 16, '#ffffff', { align: 'left', weight: 700 })
            for (let i = 0; i <= LAP; i++) {
              const x = 34 + i * 29.2
              p.rect(x - 2, 120, 4, 22, i < at ? '#ffe07a' : '#ffffff', 2)
              if (i === LAP) for (let k = 0; k < 8; k++) p.rect(x + 2 + (k % 4) * 5, 100 + Math.floor(k / 4) * 5 + (k % 4) * 0, 5, 5, (k + Math.floor(k / 4)) % 2 ? '#1c2420' : '#ffffff')
            }
            rabbit(p, 34 + at * 29.2, 118)
            p.rect(26, 184, 308, 128, '#6b4a2c', 14)
            p.rect(33, 191, 294, 114, '#23483a', 8)
            p.text(q.text, W / 2, 250, 46, '#f7fbf2', { max: 272, weight: 700 })
          },
        }
      },
      back(q) {
        q.sky('#8fd0ef', '#cdeef2', '#7cc06e')
        q.oval(70, 150, 170, 60, '#9ad48a')
        q.oval(300, 156, 180, 62, '#8accc0')
        q.rect(0, 136, W, H, '#6db560')
        q.rect(0, 118, W, 46, '#c87a4d')
        for (const y of [118, 163]) q.rect(0, y, W, 2.5, '#f4e6d4')
        const r = new Rng(6)
        for (let i = 0; i < 60; i++) {
          const x = r.range(0, W)
          const y = r.range(180, H)
          q.line([x - 3, y - 6, x, y, x + 3, y - 6], '#58a04e', 1.8)
        }
      },
    })
  },
})
