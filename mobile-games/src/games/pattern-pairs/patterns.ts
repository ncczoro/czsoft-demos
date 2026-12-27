import type { Pen } from '../../engine/pen.ts'

/** Textile and tile patterns from twelve places, drawn in a 60 × 60 box from 0,0. */
export interface Pattern {
  en: string
  vi: string
  draw(p: Pen): void
}
/** Small squares from rows of characters, for woven and knitted patterns. */
function weave(p: Pen, rows: string[], colors: Record<string, string>): void {
  const size = 60 / rows.length
  rows.forEach((row, y) => [...row].forEach((c, x) => colors[c] && p.rect(x * size, y * size, size + 0.3, size + 0.3, colors[c])))
}
/** Eight-fold symmetry from one quarter. */
const mirror = (rows: string[]): string[] => {
  const wide = rows.map((r) => r + [...r].reverse().join(''))
  return [...wide, ...[...wide].reverse()]
}

export const PATTERNS: Pattern[] = [
  {
    en: 'Kente, Ghana',
    vi: 'Vải kente, Ghana',
    draw(p) {
      p.rect(0, 0, 60, 60, '#e8a417')
      for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) {
        const x = i * 30
        const y = j * 30
        if ((i + j) % 2) for (let k = 0; k < 5; k++) p.rect(x, y + k * 6, 30, 3.4, ['#1f7a3f', '#c22f2a', '#1b1b1b'][k % 3]!)
        else for (let k = 0; k < 3; k++) {
          p.rect(x + 3 + k * 4, y + 3 + k * 4, 24 - k * 8, 24 - k * 8, ['#c22f2a', '#1b1b1b', '#1f7a3f'][k]!)
        }
      }
    },
  },
  {
    en: 'Tartan, Scotland',
    vi: 'Vải tartan, Scotland',
    draw(p) {
      p.rect(0, 0, 60, 60, '#a8231f')
      const bands = [[8, 14, '#123f2a'], [38, 14, '#123f2a'], [28, 4, '#16244d'], [13.5, 2, '#f2d25c'], [43.5, 2, '#f2d25c'], [0, 2, '#ffffff'], [58, 2, '#ffffff']] as const
      for (const [at, w, c] of bands) p.fade(0.62, () => p.rect(at, 0, w, 60, c))
      for (const [at, w, c] of bands) p.fade(0.62, () => p.rect(0, at, 60, w, c))
    },
  },
  {
    en: 'Seigaiha waves, Japan',
    vi: 'Sóng seigaiha, Nhật Bản',
    draw(p) {
      p.rect(0, 0, 60, 60, '#1c4f8c')
      for (let row = 0; row < 8; row++) for (let i = -1; i < 4; i++) {
        const x = i * 20 + (row % 2) * 10 + 10
        const y = row * 9 + 6
        for (const [r, c] of [[11, '#ffffff'], [9, '#1c4f8c'], [7, '#ffffff'], [5, '#1c4f8c'], [3, '#ffffff']] as const) p.circle(x, y, r, c)
      }
    },
  },
  {
    en: 'Parang batik, Indonesia',
    vi: 'Batik parang, Indonesia',
    draw(p) {
      p.rect(0, 0, 60, 60, '#f1ddb3')
      p.at(30, 30, () => {
        for (let i = -4; i <= 4; i++) {
          p.rect(-50, i * 14 - 1.2, 100, 2.4, '#5a3418')
          for (let k = -5; k <= 5; k++) {
            p.oval(k * 10, i * 14 + 7, 5.6, 3.4, '#5a3418', 0.9)
            p.oval(k * 10 + 1, i * 14 + 6.4, 2.6, 1.4, '#c98a3a', 0.9)
          }
        }
      }, -0.7)
    },
  },
  {
    en: 'Zellige tiles, Morocco',
    vi: 'Gạch zellige, Morocco',
    draw(p) {
      p.rect(0, 0, 60, 60, '#f7f1e2')
      for (const [x, y] of [[0, 0], [60, 0], [0, 60], [60, 60], [30, 30]] as const) {
        for (const turn of [0, Math.PI / 4]) p.at(x, y, () => p.rect(-14, -14, 28, 28, '#12766b'), turn)
        for (const turn of [0, Math.PI / 4]) p.at(x, y, () => p.rect(-8.5, -8.5, 17, 17, '#f0b22c'), turn)
        p.circle(x, y, 5, '#b3402a')
      }
      for (const [x, y] of [[30, 0], [0, 30], [60, 30], [30, 60]] as const) p.at(x, y, () => p.rect(-6, -6, 12, 12, '#1d4f8c'), Math.PI / 4)
    },
  },
  {
    en: 'Meander, Greece',
    vi: 'Hoa văn meander, Hy Lạp',
    draw(p) {
      p.rect(0, 0, 60, 60, '#b5562b')
      p.rect(0, 3, 60, 3, '#1b1614')
      p.rect(0, 54, 60, 3, '#1b1614')
      for (const x of [0, 30]) p.line([x, 47, x, 13, x + 24, 13, x + 24, 38, x + 9, 38, x + 9, 25, x + 16, 25], '#1b1614', 4.2)
      p.line([-2, 47, 62, 47], '#1b1614', 4.2)
    },
  },
  {
    en: 'Stepped cross, Andes',
    vi: 'Thập tự bậc thang, dãy Andes',
    draw(p) {
      weave(p, mirror(['oooork', 'ooorkk', 'oorkky', 'orkkyy', 'rkkyyw', 'kkyyww']), { o: '#d8662b', r: '#8c1f2b', k: '#2a1b3d', y: '#f0b63a', w: '#fff4dc' })
    },
  },
  {
    en: 'Brocade, highlands of Vietnam',
    vi: 'Thổ cẩm Tây Nguyên, Việt Nam',
    draw(p) {
      p.rect(0, 0, 60, 60, '#161a2b')
      for (const y of [4, 53]) p.rect(0, y, 60, 3, '#d8342f')
      for (let i = 0; i < 3; i++) {
        const x = 10 + i * 20
        p.poly([x, 12, x + 9, 30, x, 48, x - 9, 30], '#d8342f')
        p.poly([x, 18, x + 6, 30, x, 42, x - 6, 30], '#f3c23c')
        p.poly([x, 24, x + 3, 30, x, 36, x - 3, 30], '#161a2b')
      }
      for (let i = 0; i < 4; i++) for (const y of [15, 45]) p.poly([i * 20, y - 4, i * 20 + 4, y, i * 20, y + 4, i * 20 - 4, y], '#ffffff')
    },
  },
  {
    en: 'Paisley, India',
    vi: 'Hoa văn paisley, Ấn Độ',
    draw(p) {
      p.rect(0, 0, 60, 60, '#6b1f4a')
      const drop = (x: number, y: number, k: number, turn: number) => p.at(x, y, () => {
        for (const [size, c] of [[1, '#f2b84b'], [0.74, '#1f6f6a'], [0.46, '#fbe7c6']] as const) p.at(0, 3 * (1 - size), () => p.shape(c, (q) => {
          q.moveTo(8, -17)
          q.bezierCurveTo(16, -4, 13, 15, 0, 15)
          q.bezierCurveTo(-14, 15, -14, -4, -2, -6)
          q.bezierCurveTo(6, -8, 9, -11, 8, -17)
        }), 0, size)
        p.circle(0, 5, 2.6, '#c8362f')
      }, turn, k)
      drop(18, 20, 1, 0)
      drop(43, 41, 1, Math.PI)
      for (const [x, y] of [[44, 12], [14, 48], [52, 20], [6, 38], [30, 54], [30, 5]] as const) p.circle(x, y, 2.4, '#f2b84b')
    },
  },
  {
    en: 'Azulejo tiles, Portugal',
    vi: 'Gạch azulejo, Bồ Đào Nha',
    draw(p) {
      p.rect(0, 0, 60, 60, '#f8fbff')
      p.clip(0, 0, 60, 60, 0, () => {
        for (const [x, y] of [[0, 0], [60, 0], [0, 60], [60, 60]] as const) {
          p.ring(x, y, 26, '#1f4fa3', 4)
          p.ring(x, y, 18, '#7ba7e0', 3)
          p.circle(x, y, 9, '#1f4fa3')
        }
        for (let i = 0; i < 4; i++) p.at(30, 30, () => p.oval(0, -11, 5, 10, '#1f4fa3'), (i * Math.PI) / 2)
        for (let i = 0; i < 4; i++) p.at(30, 30, () => p.oval(0, -8, 2.4, 5, '#f2c14e'), (i * Math.PI) / 2)
        p.circle(30, 30, 3.5, '#f2c14e')
      })
    },
  },
  {
    en: 'Selburose knit, Norway',
    vi: 'Áo len Selburose, Na Uy',
    draw(p) {
      p.rect(0, 0, 60, 60, '#f4f1ea')
      weave(p, mirror(['x..x...', '...xx..', '...xxx.', 'xxx.xx.', '.xxx.x.', '..xxx..', '......x']), { x: '#b3262e' })
    },
  },
  {
    en: 'Ikat silk, Uzbekistan',
    vi: 'Lụa ikat, Uzbekistan',
    draw(p) {
      p.rect(0, 0, 60, 60, '#f6e9cf')
      const blot = (x: number, w: number, h: number, c: string) => p.shape(c, (q) => {
        // The dye runs along the threads, so edges come out feathered.
        q.moveTo(x, 30 - h)
        for (let i = 0; i <= 8; i++) q.lineTo(x + (w * i) / 8, 30 - h * (1 - (i / 8) ** 1.4) - (i % 2 ? 3.5 : 0))
        for (let i = 8; i >= -8; i--) q.lineTo(x + (w * i) / 8, 30 + h * (1 - Math.abs(i / 8) ** 1.4) + (i % 2 ? 3.5 : 0))
        for (let i = -8; i <= 0; i++) q.lineTo(x + (w * i) / 8, 30 - h * (1 - Math.abs(i / 8) ** 1.4) - (i % 2 ? 3.5 : 0))
      })
      p.clip(0, 0, 60, 60, 0, () => {
        for (const x of [0, 60]) {
          blot(x, 15, 30, '#1d6b8f')
          blot(x, 9, 18, '#f0b22c')
        }
        blot(30, 16, 29, '#c22f45')
        blot(30, 10.5, 19, '#f6e9cf')
        blot(30, 6, 10, '#23233f')
      })
    },
  },
]
