import { quiz } from '../../shared/quiz.ts'
import { define, W } from '../../engine/index.ts'
import { ask } from './rules.ts'
import type { Place } from './places.ts'

export default define({
  id: 'capital-dash',
  bg: '#0f3d4c',
  text: {
    en: {
      title: 'Capital Dash',
      how: ['Pick the capital, or the country it belongs to.', 'Answers in a row score more. A wrong one costs three seconds.'],
      options: ['60 seconds', 'No clock'],
      capital: 'Capital of',
      country: 'is the capital of',
      right: 'Right',
      streak: 'In a row',
    },
    vi: {
      title: 'Đố Vui Thủ Đô',
      how: ['Chọn thủ đô, hoặc nước có thủ đô đó.', 'Đúng liên tiếp được thêm điểm. Sai mất ba giây.'],
      options: ['60 giây', 'Không giờ'],
      capital: 'Thủ đô của',
      country: 'là thủ đô của',
      right: 'Đúng',
      streak: 'Liên tiếp',
    },
  },
  make(ctx) {
    const { t, lang, rng } = ctx
    const seen = new Set<Place>()
    return quiz(ctx, {
      seconds: ctx.option ? 0 : 60,
      count: 20,
      accent: '#7fe0c8',
      words: { right: t.right, streak: t.streak },
      ask(n) {
        const { place, back, choices, answer } = ask(n, lang, rng, seen)
        const capital = lang === 'vi' ? place.capitalVi : place.capital
        return {
          say: back ? `${capital} ${t.country}` : `${t.capital} ${place[lang]}?`,
          choices: choices.map((text) => ({ text })),
          answer,
          draw(p) {
            p.rect(30, 196, 300, 112, '#0a2a35', 20)
            p.rect(30, 190, 300, 112, '#f5efe0', 20)
            p.text(back ? t.country : t.capital, W / 2, back ? 272 : 218, 17, '#5e6b6d', { weight: 500 })
            p.text(back ? capital : place[lang], W / 2, back ? 230 : 262, 34, '#12313b', { max: 270 })
          },
        }
      },
      back(q) {
        q.sky('#2b7f8c', '#1a5a69', '#0f3d4c')
        // A globe of plain lines: no borders and no map, so nothing to dispute.
        q.circle(W / 2, 108, 74, '#a9dbe0')
        q.clip(W / 2 - 74, 34, 148, 148, 74, () => q.circle(W / 2 - 20, 90, 74, '#c9ebec'))
        for (const rx of [0, 28, 54]) {
          q.at(W / 2, 108, () => q.ring(0, 0, 74, 'rgb(15 61 76 / 0.35)', 2), 0, Math.max(0.02, rx / 74), 1)
        }
        for (const y of [-40, 0, 40]) {
          const half = Math.sqrt(74 * 74 - y * y)
          q.rect(W / 2 - half, 107 + y, half * 2, 2, 'rgb(15 61 76 / 0.35)')
        }
        // A pin on it.
        q.poly([W / 2 + 12, 88, W / 2 + 32, 88, W / 2 + 22, 116], '#e5534b')
        q.circle(W / 2 + 22, 82, 13, '#e5534b')
        q.circle(W / 2 + 22, 82, 5, '#ffffff')
      },
    })
  },
})
