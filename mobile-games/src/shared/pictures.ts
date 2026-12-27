import type { Pen } from '../engine/index.ts'

/** Small pictures for tiles and cards, drawn in code: no image files, no emoji fonts. Each fits a 32 × 32 square around 0, 0. */
export const PICTURES: readonly { en: string; vi: string; draw: (p: Pen) => void }[] = [
  {
    en: 'sun',
    vi: 'mặt trời',
    draw(p) {
      p.star(0, 0, 16, '#f2a93b', 10, 0.68)
      p.circle(0, 0, 9, '#ffd75e')
    },
  },
  {
    en: 'moon',
    vi: 'mặt trăng',
    draw(p) {
      p.shape('#6f7fd8', (c) => {
        c.arc(-1, 0, 14, 0.7, Math.PI * 2 - 0.7)
        c.quadraticCurveTo(-3, 0, 9.700, 9)
      })
      p.star(9, -3, 4.5, '#f2c84b')
    },
  },
  {
    en: 'leaf',
    vi: 'chiếc lá',
    draw(p) {
      p.shape('#3fae6a', (c) => {
        c.moveTo(-13, 13)
        c.bezierCurveTo(-17, -9, 2, -16, 14, -13)
        c.bezierCurveTo(16, 3, 8, 17, -13, 13)
      })
      p.line([-14, 14, 9, -8], '#1f7040', 2)
      p.line([-4, 4, -4, -5], '#1f7040', 1.5)
      p.line([-2, 3, 7, 4], '#1f7040', 1.5)
    },
  },
  {
    en: 'fish',
    vi: 'con cá',
    draw(p) {
      p.poly([6, 0, 16, -9, 16, 9], '#e8743b')
      p.oval(-2, 0, 13, 9.5, '#f59a5a')
      p.shape('#ffe0c4', (c) => c.ellipse(-2, 4, 9, 4, 0, 0, 7))
      p.circle(-8, -2.5, 2, '#231712')
      p.arc(-3, 0, 6, -0.9, 0.9, '#e8743b', 1.8)
    },
  },
  {
    en: 'flower',
    vi: 'bông hoa',
    draw(p) {
      for (let i = 0; i < 6; i++) p.circle(Math.cos(i * 1.047) * 8.5, Math.sin(i * 1.047) * 8.5, 6.6, '#ee7fb3')
      p.circle(0, 0, 5.6, '#ffd75e')
    },
  },
  {
    en: 'mushroom',
    vi: 'cây nấm',
    draw(p) {
      p.rect(-5, 0, 10, 14, '#f1dcc0', 4)
      p.shape('#d8433a', (c) => c.ellipse(0, 1, 15, 14, 0, Math.PI, 0))
      for (const [x, y, r] of [[-7, -4, 2.8], [2, -8, 3.2], [8, -3, 2.3]]) p.circle(x!, y!, r!, '#ffffff')
    },
  },
  {
    en: 'boat',
    vi: 'chiếc thuyền',
    draw(p) {
      p.rect(-1, -15, 2, 21, '#7a5332')
      p.poly([2, -14, 13, 3, 2, 3], '#4a90e8')
      p.poly([-3, -10, -3, 3, -11, 3], '#a9d0ff')
      p.shape('#a8682a', (c) => (c.moveTo(-15, 6), c.lineTo(15, 6), c.quadraticCurveTo(11, 15, 5, 15), c.lineTo(-6, 15), c.quadraticCurveTo(-12, 15, -15, 6)))
    },
  },
  {
    en: 'house',
    vi: 'ngôi nhà',
    draw(p) {
      p.rect(-11, -2, 22, 16, '#f1dcc0', 2)
      p.poly([-16, 0, 0, -15, 16, 0], '#c4463c')
      p.rect(-3.5, 4, 7, 10, '#7a5332', 1.5)
    },
  },
  {
    en: 'umbrella',
    vi: 'cái ô',
    draw(p) {
      p.line([0, -13, 0, 11], '#5a4a78', 2.4)
      p.arc(3.5, 11, 3.5, 0, Math.PI, '#5a4a78', 2.4)
      p.shape('#9a6be8', (c) => c.arc(0, 0, 15, Math.PI, 0))
      for (const x of [-10, 0, 10]) p.shape('#6039a8', (c) => c.ellipse(x, 0.5, 5, 3, 0, Math.PI, 0))
    },
  },
  {
    en: 'cactus',
    vi: 'cây xương rồng',
    draw(p) {
      p.line([-10, -5, -10, 1, 0, 1], '#2f8a52', 5.5)
      p.line([10, -8, 10, -3, 0, -3], '#2f8a52', 5.5)
      p.rect(-4.5, -15, 9, 22, '#3fae6a', 4.5)
      p.poly([-9, 6, 9, 6, 6, 15, -6, 15], '#c4703c')
    },
  },
  {
    en: 'bell',
    vi: 'cái chuông',
    draw(p) {
      p.circle(0, 12, 3.6, '#ad6c0c')
      p.shape('#f2a93b', (c) => (c.moveTo(-14, 9), c.quadraticCurveTo(-9, 5, -9, -4), c.quadraticCurveTo(-8, -14, 0, -14), c.quadraticCurveTo(8, -14, 9, -4), c.quadraticCurveTo(9, 5, 14, 9)))
      p.rect(-15, 7, 30, 4, '#cf8a1e', 2)
      p.line([-4, -8, -5, 1], '#ffdb9c', 2.4)
    },
  },
  {
    en: 'snowflake',
    vi: 'bông tuyết',
    draw(p) {
      for (let i = 0; i < 3; i++) {
        p.at(0, 0, () => {
          p.line([0, -14, 0, 14], '#3f9fd8', 2.8)
          for (const s of [-1, 1]) p.line([-4.5, s * 12, 0, s * 7.5, 4.5, s * 12], '#3f9fd8', 2.2)
        }, (i * Math.PI) / 3)
      }
    },
  },
  {
    en: 'apple',
    vi: 'quả táo',
    draw(p) {
      p.shape('#d8433a', (c) => (c.moveTo(0, -6), c.bezierCurveTo(-18, -14, -17, 15, -4, 14), c.quadraticCurveTo(0, 12, 4, 14), c.bezierCurveTo(17, 15, 18, -14, 0, -6)))
      p.line([0, -6, 2, -13], '#6b4a26', 2.4)
      p.oval(7, -12, 5, 2.6, '#3fae6a', -0.4)
      p.oval(-7, -1, 2, 4, '#ffa49d', 0.3)
    },
  },
  {
    en: 'key',
    vi: 'chìa khóa',
    draw(p) {
      p.at(0, 0, () => {
        p.ring(0, -8, 5.5, '#c99a2e', 4.5)
        p.rect(-2.2, -2, 4.4, 18, '#c99a2e', 2)
        p.rect(0, 8, 8, 3.6, '#c99a2e', 1)
        p.rect(0, 13, 6, 3.6, '#c99a2e', 1)
      }, 0.6)
    },
  },
]
