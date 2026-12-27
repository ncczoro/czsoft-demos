import { approach, Buttons, Carry, clamp, define, H, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { buy, canJoin, fight, levelOf, LINE, LIVES, nextRound, PRICE, reroll, rival, ROUNDS, sell, shift, start, type Animal, type Fighter, type Frame, type Kind } from './rules.ts'

const SLOT = 66
/** The first in line stands on the right, nearest the rivals. */
const slotX = (i: number) => W - 48 - i * SLOT
const LINE_Y = 176
const SHOP_Y = 414
const shopX = (i: number) => 68 + i * 112
/** In a fight my team comes from below and theirs from above: a phone has more height than width. */
const spot = (side: number, i: number) => (side ? { x: 226, y: 266 - i * 57 } : { x: 134, y: 354 + i * 57 })

export default define({
  id: 'pocket-squad',
  bg: '#7fb8a4',
  text: {
    en: {
      title: 'Pocket Squad',
      how: ['Tap an animal in the shop, then a place in your line. Two of a kind join and grow.', 'The fights run by themselves. The one on the right goes first.', 'Get through ten rounds with four lives.'],
      round: 'Round',
      level: 'level',
      wins: 'Wins',
      coins: 'Coins',
      fight: 'Fight!',
      more: 'New shop',
      sell: 'Sell',
      front: 'Front',
      hint: 'Tap an animal to see what it does',
      won: 'You win this round',
      lost: 'You lose this round',
      drawn: 'A draw',
      done: 'What a squad!',
      over: 'The squad goes home',
      names: { hedgehog: 'Hedgehog', duck: 'Duck', fox: 'Fox', turtle: 'Turtle', bee: 'Bee', bear: 'Bear', owl: 'Owl', frog: 'Frog' },
      does: {
        hedgehog: 'When it faints: {2n} damage to the first enemy',
        duck: 'Before a fight: the friend in front gets +{n} / +{n}',
        fox: 'Before a fight: {2n} damage to the last enemy',
        turtle: 'Takes {n} less damage from every hit',
        bee: 'When it faints: the next in line gets +{n} / +{2n}',
        bear: 'Gets +{n} attack every time it is hit',
        owl: 'After each round: the friend in front keeps +{n} / +{n}',
        frog: 'When bought: a friend keeps +{n} / +{n}',
      },
    },
    vi: {
      title: 'Biệt Đội Bỏ Túi',
      how: ['Chạm vào một con vật trong tiệm rồi chạm vào chỗ trống trong đội. Hai con giống nhau sẽ gộp lại.', 'Trận đấu tự chạy. Con đứng bên phải đánh trước.', 'Vượt mười vòng với bốn mạng.'],
      round: 'Vòng',
      level: 'cấp',
      wins: 'Thắng',
      coins: 'Xu',
      fight: 'Đấu!',
      more: 'Đổi hàng',
      sell: 'Bán',
      front: 'Đi đầu',
      hint: 'Chạm vào con vật để xem khả năng',
      won: 'Bạn thắng vòng này',
      lost: 'Bạn thua vòng này',
      drawn: 'Hòa',
      done: 'Đội hình tuyệt vời!',
      over: 'Cả đội về nhà',
      names: { hedgehog: 'Nhím', duck: 'Vịt', fox: 'Cáo', turtle: 'Rùa', bee: 'Ong', bear: 'Gấu', owl: 'Cú', frog: 'Ếch' },
      does: {
        hedgehog: 'Khi ngất: gây {2n} sát thương cho con đứng đầu bên kia',
        duck: 'Trước trận: bạn đứng trước được +{n} / +{n}',
        fox: 'Trước trận: gây {2n} sát thương cho con đứng cuối bên kia',
        turtle: 'Mỗi lần bị đánh chịu ít hơn {n}',
        bee: 'Khi ngất: con kế tiếp được +{n} / +{2n}',
        bear: 'Mỗi lần bị đánh được +{n} tấn công',
        owl: 'Sau mỗi vòng: bạn đứng trước được +{n} / +{n} mãi mãi',
        frog: 'Khi mua: một bạn trong đội được +{n} / +{n} mãi mãi',
      },
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(rng)
    let at = -1
    let seen: { a: Animal; left: number } | null = null
    // The fight that is being shown.
    let show: { frames: Frame[]; result: number; i: number; wait: number; place: Map<number, number>; hop: number; said: boolean } | null = null
    const hud = () => ctx.hud([t.round, `${s.round}/${ROUNDS}`], [t.wins, s.won], [word(lang, 'lives'), `${s.lives}/${LIVES}`], [t.coins, s.coins])
    hud()
    const animal = (place: number) => (place < 0 ? null : place < LINE ? s.line[place] : s.shop[place - LINE]) ?? null
    const about = (a: Animal) => {
      const n = levelOf(a)
      return t.does[a.kind].replaceAll('{n}', String(n)).replaceAll('{2n}', String(n * 2))
    }
    const carry = new Carry({
      at(x, y) {
        if (Math.abs(y - LINE_Y) < 62) {
          const i = Math.round((W - 48 - x) / SLOT)
          if (i >= 0 && i < LINE) return i
        }
        if (Math.abs(y - SHOP_Y) < 66) {
          const i = Math.floor((x - 12) / 112)
          if (i >= 0 && i < 3) return LINE + i
        }
        return -1
      },
      can: (place) => !!animal(place),
      pick(place) {
        const a = animal(place)!
        seen = { a, left: 0 }
        sfx.pick()
        ctx.say(`${t.names[a.kind]} ${a.hit} / ${a.hp}. ${about(a)}`)
      },
      drop(from, to) {
        if (to < 0 || to >= LINE) return false
        const a = animal(from)!
        const twin = canJoin(animal(to), a)
        const before = levelOf(animal(to) ?? a)
        const ok = from < LINE ? shift(s, from, to) : buy(s, from - LINE, to, rng)
        if (!ok) {
          if (from >= LINE && s.coins < PRICE) sfx.bad()
          return false
        }
        const now = animal(to)!
        seen = { a: now, left: 0 }
        if (twin) {
          const grew = levelOf(now) > before
          sfx.good(grew ? 9 : 5)
          fx.burst(slotX(to), LINE_Y, '#fff1a8', grew ? 24 : 12, 150)
          fx.note(grew ? '★' : '+1', slotX(to), LINE_Y - 44, '#ffffff', 24)
        } else sfx.drop()
        hud()
        return true
      },
    })
    const go = () => {
      if (!s.line.some(Boolean)) return sfx.bad()
      carry.release()
      seen = null
      const { frames, result } = fight(s.line, rival(s.round, rng))
      show = { frames, result, i: 0, wait: 0.7, place: new Map(), hop: 0, said: false }
      sfx.tone(300, 260, { type: 'triangle', vol: 0.4, slide: 600 })
    }
    const buttons = new Buttons()
      .add(t.more, 12, 560, 104, () => (reroll(s, rng) ? (sfx.tap(), carry.release(), hud()) : sfx.bad()), { key: 'r', off: () => s.coins < 1 })
      .add(t.sell, 126, 560, 78, () => {
        if (carry.from < 0 || carry.from >= LINE) return
        sell(s, carry.from)
        carry.release()
        seen = null
        sfx.drop()
        hud()
      }, { key: 's', off: () => carry.from < 0 || carry.from >= LINE })
      .add(t.fight, 214, 560, 134, go, { key: 'f', on: () => true })
    const body = (p: Pen, kind: Kind) => {
      p.oval(0, 24, 20, 5, 'rgb(0 0 0 / 0.2)')
      if (kind === 'hedgehog') {
        for (let i = 0; i < 9; i++) {
          const a = Math.PI * 0.72 + (i / 8) * Math.PI
          p.poly([Math.cos(a - 0.2) * 17, Math.sin(a - 0.2) * 17 + 3, Math.cos(a) * 29, Math.sin(a) * 29 + 3, Math.cos(a + 0.2) * 17, Math.sin(a + 0.2) * 17 + 3], '#6b4a35')
        }
        p.circle(0, 4, 20, '#7d583f')
        p.oval(9, 8, 13, 12, '#e9c9a2')
        p.circle(20, 9, 3.6, '#2b1d16')
      } else if (kind === 'duck') {
        p.circle(0, 6, 19, '#ffd34d')
        p.circle(5, -8, 13, '#ffdf73')
        p.poly([15, -9, 28, -5, 15, -1], '#f58a2a')
        p.oval(-6, 8, 10, 7, '#f0b92e', -0.3)
      } else if (kind === 'fox') {
        p.poly([-26, 14, -8, 0, -6, 18], '#e8762c')
        p.poly([-28, 15, -20, 8, -19, 17], '#ffffff')
        p.circle(2, 4, 18, '#f0863a')
        for (const d of [-9, 9]) p.poly([d - 7, -8, d + 2, -26, d + 8, -7], '#e8762c')
        p.shape('#ffffff', (c) => {
          c.moveTo(-10, 8)
          c.quadraticCurveTo(4, 26, 20, 8)
          c.quadraticCurveTo(4, 12, -10, 8)
        })
        p.circle(14, 8, 3, '#2b1d16')
      } else if (kind === 'turtle') {
        p.oval(19, 8, 10, 8.5, '#8fcf7a')
        p.oval(-4, 18, 18, 5, '#8fcf7a')
        p.shape('#3f8f5c', (c) => {
          c.moveTo(-24, 16)
          c.bezierCurveTo(-24, -20, 17, -20, 17, 16)
        })
        for (const [dx, dy] of [[-12, 5], [-3, -4], [6, 5]] as const) p.circle(dx, dy, 5, '#5fb57c')
      } else if (kind === 'bee') {
        p.oval(-6, -13, 8, 13, '#e4f6ff', -0.5)
        p.oval(7, -13, 8, 13, '#e4f6ff', 0.4)
        p.oval(0, 5, 22, 16, '#ffd34d')
        for (const d of [-9, 1]) p.rect(d, d < 0 ? -7 : -10, 6, d < 0 ? 24 : 30, '#3a2c1c', 2)
        p.poly([-21, 3, -30, 6, -21, 9], '#3a2c1c')
      } else if (kind === 'bear') {
        for (const d of [-13, 13]) p.circle(d, -14, 7.5, '#80573b')
        p.circle(0, 3, 22, '#96694a')
        p.oval(4, 10, 11, 8.5, '#e2bd97')
        p.oval(5, 6, 4, 3, '#2b1d16')
      } else if (kind === 'owl') {
        for (const d of [-13, 13]) p.poly([d - 6, -14, d + (d < 0 ? -3 : 3), -27, d + 6, -14], '#75599e')
        p.oval(0, 3, 20, 23, '#8a6cb8')
        p.oval(0, 11, 12, 13, '#c9b4e6')
        for (const d of [-8, 8]) p.circle(d, -5, 8.5, '#ffffff')
        p.poly([-3, 1, 3, 1, 0, 8], '#f5a52a')
      } else {
        for (const d of [-10, 10]) p.circle(d, -12, 8, '#5fb857')
        p.oval(0, 6, 23, 17, '#6fcb66')
        p.arc(2, 6, 11, 0.3, Math.PI - 0.3, '#2f6b33', 2.4)
      }
      // Eyes, in the place that suits each face.
      const [x, y, gap] = { hedgehog: [10, 1, 0], duck: [9, -11, 0], fox: [4, 0, 7], turtle: [21, 5, 0], bee: [15, 1, 0], bear: [1, -2, 7], owl: [0, -5, 8], frog: [1, -12, 10] }[kind] as [number, number, number]
      for (const d of gap ? [-gap, gap] : [0]) {
        if (kind === 'frog') p.circle(x + d - 1, y, 5.5, '#ffffff')
        p.circle(x + d, y, kind === 'owl' ? 4 : 2.8, '#22170f')
      }
    }
    const stats = (p: Pen, a: Animal, x: number, y: number) => {
      p.poly([x - 27, y + 29, x - 14, y + 24, x - 1, y + 29, x - 4, y + 44, x - 14, y + 49, x - 24, y + 44], '#f0a52a')
      p.text(a.hit, x - 14, y + 37, 15, '#3a2408', { weight: 800 })
      p.heart(x + 14, y + 37, 13.5, '#d8443c')
      p.text(Math.max(0, a.hp), x + 14, y + 37.5, 14, '#ffffff', { weight: 800 })
    }
    const stars = (p: Pen, a: Animal, x: number, y: number) => {
      const n = levelOf(a)
      for (let i = 0; i < n; i++) if (n > 1) p.star(x + (i - (n - 1) / 2) * 13, y, 6.5, '#ffd34d')
    }
    const beast = (p: Pen, a: Animal, x: number, y: number, k = 1) => {
      p.at(x, y, () => body(p, a.kind), 0, k)
      stats(p, a, x, y)
      stars(p, a, x, y - 33)
    }
    const next = () => {
      const result = show!.result
      show = null
      const end = nextRound(s, result, rng)
      hud()
      if (end) ctx.end({ won: end === 'won', title: end === 'won' ? t.done : t.over, score: s.won, lines: [`${t.wins} ${s.won}`, `${t.round} ${s.round}/${ROUNDS}`], delay: 300 })
    }
    return {
      state: s,
      get live() {
        return !!show
      },
      down(x, y) {
        if (!show) carry.down(x, y)
      },
      move(x, y) {
        if (!show) carry.move(x, y)
      },
      up(x, y, _, cancelled) {
        if (!show) carry.up(x, y, cancelled)
      },
      tap(x, y) {
        at = -1
        if (show) return void (show.wait = Math.min(show.wait, 0.05), show.said || (show.i = Math.min(show.frames.length - 1, show.i + 3)))
        if (y >= 556 && buttons.tap(x, y)) return
        carry.tap(x, y)
      },
      key(key) {
        if (show) return key === 'ok'
        if (key === 'left' || key === 'right') {
          // The line runs from right to left, the shop from left to right.
          const step = key === 'right' ? 1 : -1
          const place = at < 0 ? 0 : at < LINE ? at - step : at + step
          at = at < 0 ? LINE : at < LINE ? (place < 0 ? LINE : place >= LINE ? LINE - 1 : place) : place >= LINE + 3 ? LINE + 2 : place < LINE ? LINE - 1 : place
        } else if (key === 'up') at = 0
        else if (key === 'down') at = LINE
        else if (key === 'ok') {
          if (at >= 0) carry.ok(at)
          else at = LINE
        } else return buttons.key(key)
        const a = animal(at)
        if (a && key !== 'ok') ctx.say(`${t.names[a.kind]} ${a.hit} / ${a.hp}`)
        return true
      },
      update(dt) {
        if (!show) return
        show.hop = Math.max(0, show.hop - dt * 4)
        // Those who are left close the gap.
        const { teams } = show.frames[show.i]!
        for (const side of [0, 1] as const) teams[side].forEach((a, i) => show!.place.set(a.id, approach(show!.place.get(a.id) ?? i, i, 9, dt)))
        show.wait -= dt
        if (show.wait > 0) return
        if (show.i < show.frames.length - 1) {
          const was = show.frames[show.i]!
          const now = show.frames[++show.i]!
          show.wait = now.beat.kind === 'clash' ? 0.5 : 0.42
          for (const side of [0, 1] as const) now.teams[side].forEach((a, i) => {
            const old = was.teams[side].find((b) => b.id === a.id)
            const { x, y } = spot(side, i)
            if (old && old.hp > a.hp) fx.note(`−${old.hp - a.hp}`, x, y - 26, '#ffffff', 24)
            else if (old && (old.hp < a.hp || old.hit < a.hit)) fx.note('+', x, y - 30, '#fff1a8', 26)
          })
          if (now.beat.kind === 'clash') {
            show.hop = 1
            sfx.hit()
            fx.burst(W / 2, 310, '#ffffff', 10, 140)
          } else if (now.beat.kind === 'faint') sfx.tone(240, 160, { type: 'sine', vol: 0.3, slide: 90 })
          else sfx.tone(640, 90, { type: 'triangle', vol: 0.25 })
        } else if (!show.said) {
          show.said = true
          show.wait = 1.5
          const text = show.result > 0 ? t.won : show.result < 0 ? t.lost : t.drawn
          ctx.say(text)
          if (show.result > 0) sfx.win()
          else if (show.result < 0) sfx.lose()
        } else next()
      },
      draw(p) {
        p.still('field', (q) => {
          q.sky('#a9dbe8', '#cfeadf', '#8cc7a0')
          q.oval(80, 128, 150, 60, '#9ccfae')
          q.oval(300, 132, 170, 66, '#90c6a2')
          q.rect(0, 128, W, H, '#7fb87f')
          const r = new Rng(2)
          for (let i = 0; i < 40; i++) {
            const x = r.range(0, W)
            const y = r.range(136, H)
            q.line([x - 3, y - 5, x, y, x + 3, y - 5], '#6aa46c', 1.8)
          }
        })
        if (show) {
          const { teams } = show.frames[show.i]!
          p.rect(0, 0, W, H, 'rgb(20 60 50 / 0.42)')
          p.oval(W / 2, 312, 150, 74, 'rgb(255 255 255 / 0.14)')
          for (const side of [1, 0] as const) teams[side].forEach((a: Fighter, i) => {
            const { x, y } = spot(side, show!.place.get(a.id) ?? i)
            const lunge = i === 0 ? Math.sin(show!.hop * Math.PI) * (side ? -1 : 1) : 0
            p.at(x + lunge * 26, y - lunge * 22, () => body(p, a.kind), 0, side ? -1 : 1, 1)
            const beside = x + (side ? 62 : -62)
            stats(p, a, beside, y - 34)
            stars(p, a, beside, y - 22)
          })
          if (show.said) {
            p.rect(30, 282, 300, 56, 'rgb(15 40 35 / 0.92)', 16)
            p.text(show.result > 0 ? t.won : show.result < 0 ? t.lost : t.drawn, W / 2, 310.5, 22, '#ffffff', { max: 280 })
          }
          return
        }
        for (let i = 0; i < LINE; i++) {
          const x = slotX(i)
          p.oval(x, LINE_Y + 24, 28, 9, 'rgb(20 60 40 / 0.28)')
          const a = s.line[i]
          const target = carry.from >= 0 && carry.from !== i && (!a || canJoin(a, animal(carry.from)) || carry.from < LINE)
          if (target) p.ring(x, LINE_Y, 29, 'rgb(255 255 255 / 0.65)', 3)
          if (carry.from === i && !carry.dragging) p.ring(x, LINE_Y, 32, '#ffffff', 4)
          if (a && !(carry.dragging && carry.from === i)) beast(p, a, x, LINE_Y)
          if (at === i) p.frame(x - 32, LINE_Y - 42, 64, 98, '#0b0f17', 4, 12)
        }
        p.text(`${t.front} ▸`, W - 14, LINE_Y - 56, 14, '#234a3c', { align: 'right' })
        // What the chosen animal does.
        p.rect(12, 252, W - 24, 80, 'rgb(255 255 255 / 0.86)', 14)
        if (seen) {
          p.text(`${t.names[seen.a.kind]}, ${t.level} ${levelOf(seen.a)}`, W / 2, 270, 17, '#1f3d33', { weight: 800 })
          p.lines(about(seen.a), W / 2, 304, W - 48, 15, '#3b5a4f', { weight: 600 })
        } else p.text(t.hint, W / 2, 292, 16, '#3b5a4f', { weight: 600, max: 310 })
        s.shop.forEach((a, i) => {
          const x = shopX(i)
          p.rect(x - 52, SHOP_Y - 62, 104, 124, a ? '#fff6e0' : 'rgb(255 255 255 / 0.25)', 14)
          p.rect(x - 52, SHOP_Y - 62, 104, 12, a ? HUES[0]!.face : 'rgb(255 255 255 / 0.2)', 6)
          if (carry.from === LINE + i && !carry.dragging) p.frame(x - 52, SHOP_Y - 62, 104, 124, HUES[1]!.face, 5, 14)
          if (at === LINE + i) p.frame(x - 55, SHOP_Y - 65, 110, 130, '#0b0f17', 4, 15)
          if (a && !(carry.dragging && carry.from === LINE + i)) beast(p, a, x, SHOP_Y - 4, 1.15)
        })
        for (let i = 0; i < 3; i++) p.disc(W / 2 - 40 + i * 13, 502, 8, { face: '#ffd34d', edge: '#b97a10', light: '#fff1b8' })
        p.text(`= 1 ${lang === 'vi' ? 'con vật' : 'animal'}`, W / 2 + 6, 502, 15, '#1f3d33', { align: 'left' })
        buttons.draw(p)
        if (carry.dragging) beast(p, animal(carry.from)!, clamp(carry.x, 34, W - 34), carry.y - 10, 1.12)
      },
    }
  },
})
