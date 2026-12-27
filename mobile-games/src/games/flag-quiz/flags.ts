import type { Pen } from '../../engine/index.ts'

type Draw = (p: Pen, w: number, h: number) => void
export interface Flag {
  en: string
  vi: string
  draw: Draw
  /** Flags that look alike: asked against each other. */
  like?: string
}

/** Bands from top to bottom; a number after a colour makes that band wider. */
const down = (...bands: (string | number)[]): Draw => {
  const list: [string, number][] = []
  for (const b of bands) if (typeof b === 'string') list.push([b, 1])
    else list.at(-1)![1] = b
  const total = list.reduce((sum, [, size]) => sum + size, 0)
  return (p, w, h) => {
    let y = 0
    for (const [color, size] of list) {
      p.rect(0, y, w, (h * size) / total + 0.4, color)
      y += (h * size) / total
    }
  }
}
/** Bands from left to right. */
const across = (...bands: string[]): Draw => (p, w, h) => bands.forEach((color, i) => p.rect((w * i) / bands.length, 0, w / bands.length + 0.4, h, color))
/** A Nordic cross, its upright nearer the pole. `size` is the width of the bars as a part of the height. */
const nordic = (field: string, cross: string, size = 0.2, inner?: string): Draw => (p, w, h) => {
  p.rect(0, 0, w, h, field)
  const bar = (size: number, color: string) => {
    p.rect(w * 0.36 - (size * h) / 2, 0, size * h, h, color)
    p.rect(0, h / 2 - (size * h) / 2, w, size * h, color)
  }
  bar(size, cross)
  if (inner) bar(0.125, inner)
}
const plus = (base: Draw, more: Draw): Draw => (p, w, h) => {
  base(p, w, h)
  more(p, w, h)
}
const star = (x: number, y: number, r: number, color: string): Draw => (p, w, h) => p.star(w * x, h * y, h * r, color, 5, 0.382)
const disc = (x: number, y: number, r: number, color: string): Draw => (p, w, h) => p.circle(w * x, h * y, h * r, color)
/** A triangle on the pole side, its point at `depth` of the width. */
const wedge = (color: string, depth: number): Draw => (p, w, h) => p.poly([0, 0, w * depth, h / 2, 0, h], color)
const crescent = (x: number, y: number, r: number, color: string, back: string, shift: number, inner = 0.8): Draw => (p, w, h) => {
  p.circle(w * x, h * y, h * r, color)
  p.circle(w * x + h * r * shift, h * y, h * r * inner, back)
}
const flag = (en: string, vi: string, draw: Draw, like?: string): Flag => ({ en, vi: vi || en, draw, like })

/** The best known come first. */
export const FLAGS: readonly Flag[] = [
  flag('Japan', 'Nhật Bản', plus(down('#ffffff'), disc(0.5, 0.5, 0.3, '#bc002d')), 'Bangladesh'),
  flag('France', 'Pháp', across('#002654', '#ffffff', '#ce1126'), 'Netherlands'),
  flag('Italy', 'Ý', across('#008c45', '#f4f5f0', '#cd212a'), 'Ireland'),
  flag('Germany', 'Đức', down('#000000', '#dd0000', '#ffcc00'), 'Belgium'),
  flag('Vietnam', 'Việt Nam', plus(down('#da251d'), star(0.5, 0.52, 0.31, '#ffff00')), 'Somalia'),
  flag('Sweden', 'Thụy Điển', nordic('#006aa7', '#fecc02'), 'Finland'),
  flag('Ukraine', 'Ukraina', down('#0057b7', '#ffd700')),
  flag('Switzerland', 'Thụy Sĩ', (p, w, h) => {
    p.rect(0, 0, w, h, '#da291c')
    p.rect(w / 2 - h * 0.1, h * 0.19, h * 0.2, h * 0.62, '#ffffff')
    p.rect(w / 2 - h * 0.31, h * 0.4, h * 0.62, h * 0.2, '#ffffff')
  }, 'Denmark'),
  flag('Ireland', '', across('#169b62', '#ffffff', '#ff883e'), 'Ivory Coast'),
  flag('Belgium', 'Bỉ', across('#000000', '#fdda24', '#ef3340'), 'Germany'),
  flag('Netherlands', 'Hà Lan', down('#ae1c28', '#ffffff', '#21468b'), 'France'),
  flag('Denmark', 'Đan Mạch', nordic('#c8102e', '#ffffff', 0.143), 'Norway'),
  flag('Norway', 'Na Uy', nordic('#ba0c2f', '#ffffff', 0.25, '#00205b'), 'Iceland'),
  flag('Finland', 'Phần Lan', nordic('#ffffff', '#002f6c', 0.27), 'Sweden'),
  flag('Iceland', '', nordic('#02529c', '#ffffff', 0.23, '#dc1e35'), 'Norway'),
  flag('Poland', 'Ba Lan', down('#ffffff', '#dc143c'), 'Indonesia'),
  flag('Indonesia', '', down('#ce1126', '#ffffff'), 'Poland'),
  flag('Thailand', 'Thái Lan', down('#a51931', '#f4f5f8', '#2d2a4a', 2, '#f4f5f8', '#a51931'), 'Laos'),
  flag('Austria', 'Áo', down('#c8102e', '#ffffff', '#c8102e'), 'Latvia'),
  flag('Greece', 'Hy Lạp', (p, w, h) => {
    down('#0d5eaf', '#ffffff', '#0d5eaf', '#ffffff', '#0d5eaf', '#ffffff', '#0d5eaf', '#ffffff', '#0d5eaf')(p, w, h)
    const s = (h * 5) / 9
    p.rect(0, 0, s, s, '#0d5eaf')
    p.rect(s * 0.4, 0, s * 0.2, s, '#ffffff')
    p.rect(0, s * 0.4, s, s * 0.2, '#ffffff')
  }),
  flag('Türkiye', 'Thổ Nhĩ Kỳ', plus(plus(down('#e30a17'), crescent(0.335, 0.5, 0.25, '#ffffff', '#e30a17', 0.25)), (p, w, h) => p.star(w * 0.55, h * 0.5, h * 0.125, '#ffffff', 5, 0.382, -Math.PI / 2)), 'Tunisia'),
  flag('Jamaica', '', (p, w, h) => {
    p.rect(0, 0, w, h, '#009b3a')
    p.poly([0, 0, w * 0.5, h / 2, 0, h], '#000000')
    p.poly([w, 0, w * 0.5, h / 2, w, h], '#000000')
    p.line([0, 0, w, h], '#fed100', h * 0.14)
    p.line([w, 0, 0, h], '#fed100', h * 0.14)
  }),
  flag('Czechia', 'Séc', plus(down('#ffffff', '#d7141a'), wedge('#11457e', 0.5)), 'Bahamas'),
  flag('Chile', '', (p, w, h) => {
    down('#ffffff', '#d52b1e')(p, w, h)
    p.rect(0, 0, h / 2, h / 2, '#0039a6')
    p.star(h / 4, h * 0.26, h * 0.13, '#ffffff', 5, 0.382)
  }, 'Cuba'),
  flag('Cuba', '', plus(plus(down('#002a8f', '#ffffff', '#002a8f', '#ffffff', '#002a8f'), wedge('#cf142b', 0.43)), star(0.145, 0.51, 0.15, '#ffffff')), 'Chile'),
  flag('Nigeria', '', across('#008751', '#ffffff', '#008751')),
  flag('Ghana', '', plus(down('#ce1126', '#fcd116', '#006b3f'), star(0.5, 0.51, 0.17, '#000000')), 'Senegal'),
  flag('Colombia', '', down('#fcd116', 2, '#003893', '#ce1126'), 'Romania'),
  flag('Peru', '', across('#d91023', '#ffffff', '#d91023'), 'Austria'),
  flag('Bangladesh', '', plus(down('#006a4e'), disc(0.45, 0.5, 0.333, '#f42a41')), 'Japan'),
  flag('Pakistan', '', (p, w, h) => {
    p.rect(0, 0, w, h, '#01411c')
    p.rect(0, 0, w / 4, h, '#ffffff')
    p.circle(w * 0.61, h * 0.52, h * 0.29, '#ffffff')
    p.circle(w * 0.655, h * 0.455, h * 0.265, '#01411c')
    p.star(w * 0.735, h * 0.3, h * 0.1, '#ffffff', 5, 0.382, 0.4)
  }, 'Türkiye'),
  flag('Laos', 'Lào', plus(down('#ce1126', '#002868', 2, '#ce1126'), disc(0.5, 0.5, 0.2, '#ffffff')), 'Thailand'),
  flag('Hungary', '', down('#ce2939', '#ffffff', '#477050'), 'Bulgaria'),
  flag('Bulgaria', '', down('#ffffff', '#00966e', '#d62612'), 'Hungary'),
  flag('Romania', '', across('#002b7f', '#fcd116', '#ce1126'), 'Colombia'),
  flag('Estonia', '', down('#0072ce', '#000000', '#ffffff'), 'Botswana'),
  flag('Lithuania', 'Litva', down('#fdb913', '#006a44', '#c1272d'), 'Ghana'),
  flag('Latvia', '', down('#9e3039', 2, '#ffffff', 1, '#9e3039', 2), 'Austria'),
  flag('Armenia', '', down('#d90012', '#0033a0', '#f2a800'), 'Colombia'),
  flag('Ivory Coast', 'Bờ Biển Ngà', across('#f77f00', '#ffffff', '#009e60'), 'Ireland'),
  flag('Senegal', '', plus(across('#00853f', '#fdef42', '#e31b23'), star(0.5, 0.52, 0.17, '#00853f')), 'Mali'),
  flag('Mali', '', across('#14b53a', '#fcd116', '#ce1126'), 'Guinea'),
  flag('Guinea', '', across('#ce1126', '#fcd116', '#009460'), 'Mali'),
  flag('Cameroon', '', plus(across('#007a5e', '#ce1126', '#fcd116'), star(0.5, 0.52, 0.17, '#fcd116')), 'Senegal'),
  flag('Somalia', '', plus(down('#4189dd'), star(0.5, 0.52, 0.27, '#ffffff')), 'Vietnam'),
  flag('Botswana', '', down('#75aadb', 9, '#ffffff', 1, '#000000', 4, '#ffffff', 1, '#75aadb', 9), 'Estonia'),
  flag('Bahamas', '', plus(down('#00778b', '#ffc72c', '#00778b'), wedge('#000000', 0.43)), 'Czechia'),
  flag('Palau', '', plus(down('#4aadd6'), disc(0.44, 0.5, 0.3, '#ffde00')), 'Bangladesh'),
  flag('Tunisia', '', plus(plus(plus(down('#e70013'), disc(0.5, 0.5, 0.25, '#ffffff')), crescent(0.5, 0.5, 0.187, '#e70013', '#ffffff', 0.22, 0.8)), (p, w, h) => p.star(w * 0.53, h * 0.5, h * 0.105, '#e70013', 5, 0.382, -Math.PI / 2)), 'Türkiye'),
  flag('Kuwait', '', plus(down('#007a3d', '#ffffff', '#ce1126'), (p, w, h) => p.poly([0, 0, w * 0.25, h / 3, w * 0.25, (h * 2) / 3, 0, h], '#000000')), 'United Arab Emirates'),
  flag('United Arab Emirates', 'UAE', plus(down('#00732f', '#ffffff', '#000000'), (p, w, h) => p.rect(0, 0, w / 4, h, '#ff0000')), 'Kuwait'),
  flag('Madagascar', '', plus(down('#fc3d32', '#007e3a'), (p, w, h) => p.rect(0, 0, w / 3, h, '#ffffff')), 'Benin'),
  flag('Benin', '', plus(down('#fcd116', '#e8112d'), (p, w, h) => p.rect(0, 0, w * 0.4, h, '#008751')), 'Madagascar'),
  flag('Mauritius', '', down('#ea2839', '#1a206d', '#ffd500', '#00a551')),
  flag('Burkina Faso', '', plus(down('#ef2b2d', '#009e49'), star(0.5, 0.52, 0.18, '#fcd116')), 'Cameroon'),
  flag('Gabon', '', down('#009e60', '#fcd116', '#3a75c4'), 'Sierra Leone'),
  flag('Sierra Leone', '', down('#1eb53a', '#ffffff', '#0072c6'), 'Gabon'),
  flag('Panama', '', (p, w, h) => {
    p.rect(0, 0, w, h, '#ffffff')
    p.rect(w / 2, 0, w / 2, h / 2, '#d21034')
    p.rect(0, h / 2, w / 2, h / 2, '#005293')
    p.star(w / 4, h * 0.26, h * 0.12, '#005293', 5, 0.382)
    p.star((w * 3) / 4, h * 0.76, h * 0.12, '#d21034', 5, 0.382)
  }),
]
