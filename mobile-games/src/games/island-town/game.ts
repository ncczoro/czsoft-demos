import { Cursor, define, easeBack, Grid, H, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { build, canBuild, done, LIKES, SIZE, start, worth, type Building, type Land } from './rules.ts'

const CELL = 54
const grid = new Grid(SIZE, SIZE, (W - SIZE * CELL) / 2, 74, CELL)
const HAND_Y = 446

export default define({
  id: 'island-town',
  bg: '#2f8fae',
  text: {
    en: {
      title: 'Island Town',
      how: ['Pick a building, then a square. The number shows what it earns there.', 'Each one likes some neighbours and dislikes others. Reach the target in 20 buildings.'],
      target: 'Target',
      left: 'To build',
      likes: 'Likes',
      dislikes: 'Dislikes',
      won: 'A lovely little town',
      lost: 'Not quite a town yet',
      names: { house: 'House', farm: 'Farm', market: 'Market', mill: 'Mill', harbour: 'Harbour', park: 'Park', sea: 'sea', grass: 'grass', trees: 'trees', rock: 'rock' },
    },
    vi: {
      title: 'Thị Trấn Trên Đảo',
      how: ['Chọn một công trình rồi chọn ô. Con số là điểm nhận được ở đó.', 'Mỗi công trình thích và ghét vài kiểu hàng xóm. Đạt mục tiêu với 20 công trình.'],
      target: 'Mục tiêu',
      left: 'Còn lại',
      likes: 'Thích',
      dislikes: 'Ghét',
      won: 'Một thị trấn xinh xắn',
      lost: 'Vẫn chưa thành thị trấn',
      names: { house: 'Nhà', farm: 'Ruộng', market: 'Chợ', mill: 'Cối xay', harbour: 'Bến tàu', park: 'Công viên', sea: 'biển', grass: 'cỏ', trees: 'cây', rock: 'đá' },
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(rng)
    const cursor = new Cursor(SIZE, SIZE, 2, 2)
    let picked = 0
    // The newest building pops up out of the ground.
    let last = -1
    let grown = 1
    const hud = () => ctx.hud([word(lang, 'score'), s.score], [t.target, s.target], [t.left, s.hand.length + s.deck.length])
    hud()
    const about = (kind: Building, good: boolean) =>
      Object.entries(LIKES[kind].near)
        .filter(([, v]) => v > 0 === good)
        .map(([k, v]) => `${t.names[k as Building | Land].toLowerCase()} ${v > 0 ? '+' : '−'}${Math.abs(v)}`)
        .join(', ')
    const pick = (i: number) => {
      if (!s.hand[i]) return
      picked = i
      sfx.tap()
      ctx.say(`${t.names[s.hand[i]]}. ${t.likes}: ${about(s.hand[i], true)}`)
    }
    const put = (cell: number) => {
      const kind = s.hand[picked]
      const points = build(s, picked, cell)
      if (points === null || !kind) return sfx.bad()
      last = cell
      fx.tween(260, (k) => (grown = 0.4 + easeBack(k) * 0.6))
      if (picked >= s.hand.length) picked = Math.max(0, s.hand.length - 1)
      const text = points < 0 ? `−${-points}` : `+${points}`
      if (points > 0) sfx.good(Math.min(9, points))
      else sfx.drop()
      fx.note(text, grid.cx(cell), grid.cy(cell) - 26, points > 0 ? '#ffffff' : '#ffb3a8', 24)
      if (points > 5) fx.burst(grid.cx(cell), grid.cy(cell), '#fff1a8', 14, 130)
      ctx.say(`${t.names[kind]} ${text}. ${word(lang, 'score')} ${s.score}`)
      hud()
      if (!done(s)) return
      const won = s.score >= s.target
      ctx.end({ won, title: won ? t.won : t.lost, score: s.score, lines: [`${t.target} ${s.target}`], delay: 1000 })
    }
    const cardX = (i: number) => 14 + i * 112
    const icon = (p: Pen, kind: Building, x: number, y: number, k = 1) => p.at(x, y, () => {
      p.oval(0, 17, 18, 4.5, 'rgb(0 0 0 / 0.18)')
      if (kind === 'house') {
        p.rect(-14, -4, 28, 21, '#fff3dc', 2)
        p.poly([-18, -3, 0, -20, 18, -3], HUES[0]!.face)
        p.rect(-4, 5, 8, 12, '#7b4b2c', 1)
        p.rect(7, 1, 5, 6, '#8fd3ff')
        p.rect(-12, 1, 5, 6, '#8fd3ff')
      } else if (kind === 'farm') {
        p.rect(-20, -14, 40, 31, '#b9853f', 4)
        for (let i = 0; i < 4; i++) p.line([-17, -8 + i * 7.5, 17, -8 + i * 7.5], '#8b5f28', 2)
        for (let i = 0; i < 12; i++) p.oval(-14 + (i % 4) * 9.4, -11 + Math.floor(i / 4) * 10, 2.4, 4.4, '#ffd34d')
      } else if (kind === 'market') {
        p.rect(-17, 2, 34, 15, '#a8683f', 2)
        for (let i = 0; i < 5; i++) p.poly([-20 + i * 8, -14, -12 + i * 8, -14, -11 + i * 7.6, 2, -19 + i * 7.6, 2], i % 2 ? '#ffffff' : HUES[1]!.face)
        for (const [dx, c] of [[-10, '#e2574c'], [-2, '#6bbf59'], [6, '#ffd34d'], [12, '#e2574c']] as const) p.circle(dx, 5, 3.4, c)
      } else if (kind === 'mill') {
        p.poly([-8, 17, 8, 17, 5, -10, -5, -10], '#efe6d6')
        p.poly([-7, -9, 0, -17, 7, -9], '#7a5a46')
        p.at(0, -9, () => {
          for (let i = 0; i < 4; i++) p.at(0, 0, () => p.rect(1, -3, 15, 6, '#c98f56', 1), (i * Math.PI) / 2 + 0.5)
        })
        p.circle(0, -9, 2.4, '#5b4030')
      } else if (kind === 'harbour') {
        p.rect(-19, 6, 38, 6, '#8a5f3d', 1)
        for (const d of [-15, 0, 15]) p.rect(d - 2, 6, 4, 12, '#6a472d')
        p.poly([-11, 0, 13, 0, 9, 7, -7, 7], HUES[3]!.face)
        p.line([1, 0, 1, -18], '#5b4030', 2)
        p.poly([3, -17, 14, -3, 3, -3], '#ffffff')
      } else {
        p.oval(0, 8, 20, 10, '#8fd37a')
        p.circle(-7, -5, 10, '#3f9b57')
        p.circle(8, -1, 8, '#57b56c')
        p.rect(-8.5, 3, 3, 8, '#7b4b2c')
        p.rect(6.5, 5, 3, 7, '#7b4b2c')
        for (const [dx, dy, c] of [[-14, 11, '#ff8fae'], [0, 13, '#ffd34d'], [13, 11, '#ffffff']] as const) p.circle(dx, dy, 2.2, c)
      }
    }, 0, k)
    return {
      state: s,
      tap(x, y) {
        cursor.hide()
        if (y >= HAND_Y && y <= HAND_Y + 92) return pick(Math.floor((x - 14) / 112))
        const cell = grid.at(x, y)
        if (cell >= 0) put(cell)
      },
      key(key) {
        if (cursor.key(key)) {
          const cell = cursor.y * SIZE + cursor.x
          const kind = s.hand[picked]
          ctx.say(canBuild(s, cell) && kind ? `${worth(s, kind, cell)}` : t.names[s.built[cell] ?? s.land[cell]!])
          return true
        }
        if (key === 'ok' && cursor.shown) return put(cursor.y * SIZE + cursor.x), true
        if (key >= '1' && key <= '3') return pick(Number(key) - 1), true
        return false
      },
      draw(p) {
        p.still('sea', (q) => {
          q.sky('#3aa0bf', '#2f8fae', '#226f92')
          const r = new Rng(4)
          for (let i = 0; i < 40; i++) {
            const x = r.range(0, W)
            const y = r.range(40, H)
            q.line([x - 7, y, x - 3, y - 2.5, x + 1, y, x + 5, y - 2.5], 'rgb(255 255 255 / 0.16)', 2)
          }
        })
        const land = (cell: number) => cell >= 0 && s.land[cell] !== 'sea'
        // Sand first, a little wider than the land, then the land.
        for (const [grow, color] of [[9, 'rgb(255 255 255 / 0.25)'], [5, '#f0dba6']] as const) for (let cell = 0; cell < SIZE * SIZE; cell++) if (land(cell)) p.rect(grid.left(cell) - grow, grid.top(cell) - grow + 3, CELL + grow * 2, CELL + grow * 2, color, 16)
        const kind = s.hand[picked]
        for (let cell = 0; cell < SIZE * SIZE; cell++) {
          if (!land(cell)) continue
          const x = grid.left(cell)
          const y = grid.top(cell)
          const cx = grid.cx(cell)
          const cy = grid.cy(cell)
          p.rect(x + 1, y + 1, CELL - 2, CELL - 2, (cell + Math.floor(cell / SIZE)) % 2 ? '#8fc66d' : '#98ce76', 8)
          const b = s.built[cell]
          const free = !b
          if (free && s.land[cell] === 'trees') for (const [dx, dy, r] of [[-11, 6, 9], [10, 3, 10], [0, -10, 9]] as const) {
            p.circle(cx + dx, cy + dy, r, '#3f8f52')
            p.circle(cx + dx - 2, cy + dy - 2, r * 0.62, '#5aab68')
          } else if (free && s.land[cell] === 'rock') {
            p.poly([cx - 17, cy + 13, cx - 11, cy - 7, cx - 1, cy - 13, cx + 6, cy + 13], '#8c94a3')
            p.poly([cx - 3, cy + 13, cx + 5, cy - 2, cx + 14, cy - 3, cx + 18, cy + 13], '#a4acba')
          }
          if (b) icon(p, b, cx, cy, cell === last ? grown : 1)
          else if (kind) {
            const points = worth(s, kind, cell)
            const good = points > 3
            p.circle(cx, cy, good ? 14 : 11.5, points < 0 ? '#c8402f' : good ? '#ffffff' : 'rgb(20 50 30 / 0.55)')
            p.text(points < 0 ? `−${-points}` : points, cx, cy + 0.5, good ? 17 : 14, good ? '#1f5a2c' : '#ffffff', { weight: 800 })
          }
        }
        cursor.draw(p, grid.x + cursor.x * CELL + 2, grid.y + cursor.y * CELL + 2, CELL - 4, CELL - 4)
        // How far the town has come.
        p.rect(18, 22, 324, 20, 'rgb(0 30 50 / 0.35)', 10)
        p.rect(18, 22, 324 * Math.max(0.03, Math.min(1, s.score / s.target)), 20, s.score >= s.target ? HUES[2]!.face : HUES[1]!.face, 10)
        p.text(`${s.score} / ${s.target}`, W / 2, 32.5, 13, '#ffffff', { weight: 800 })
        s.hand.forEach((card, i) => {
          const x = cardX(i)
          p.rect(x, HAND_Y + (i === picked ? -8 : 0), 108, 92, i === picked ? '#ffffff' : 'rgb(255 255 255 / 0.78)', 14)
          if (i === picked) p.frame(x, HAND_Y - 8, 108, 92, HUES[1]!.face, 3.5, 14)
          icon(p, card, x + 54, HAND_Y + 34 + (i === picked ? -8 : 0), 1.1)
          p.text(t.names[card], x + 54, HAND_Y + 75 + (i === picked ? -8 : 0), 15, '#173b4c', { max: 98 })
        })
        if (!kind) return
        p.text(`${t.likes}: ${about(kind, true)}`, W / 2, 570, 15, '#ffffff', { weight: 600, max: 340 })
        const bad = about(kind, false)
        if (bad) p.text(`${t.dislikes}: ${bad}`, W / 2, 596, 15, '#ffe0c9', { weight: 600, max: 340 })
      },
    }
  },
})
