import { Buttons, define, H, HUES, Rng, W, type Pen } from '../../engine/index.ts'
import { card, choose, endTurn, ENERGY, intent, play, playable, ROAD, start, type CardId, type Event, type FoeKind } from './rules.ts'

const FOE = { x: 206, y: 160 }
const ME = { x: 62, y: 300 }
const CARD_Y = 510
const WIDE = 66
const TALL = 108
const ROW = 104
type Sign = 'hit' | 'block' | 'burn' | 'weak' | 'draw' | 'heal' | 'power'

export default define({
  id: 'ember-deck',
  bg: '#1b2646',
  text: {
    en: {
      title: 'Ember Deck',
      how: ['Tap a card to read it, tap it again to play it. You have 3 energy a turn.', 'The enemy always shows what it will do next. Block it, or strike first.', 'Choose a new card after each fight. The ninth is the Frost King.'],
      fight: 'Fight',
      hp: 'Health',
      energy: 'Energy',
      end: 'End turn',
      skip: 'Take none',
      take: 'Choose one card for your deck',
      idle: 'Tap a card to read it',
      again: 'Tap again to play',
      tired: 'Not enough energy',
      blocked: 'Blocked',
      piles: 'Next cards: {a}   Played: {b}',
      done: 'The Frost King melts!',
      over: 'Your flame went out',
      does: { hit: '{n} damage', bash: 'Damage equal to your block', burn: '{n} burn', fan: 'Doubles the burn', block: '{n} block', weak: 'Enemy hits a quarter softer, {n} turns', draw: 'Draw {n}', heal: 'Heal {n}', power: 'Every hit +{n} in this fight', once: 'Once a fight', stronger: 'gets stronger' },
      foes: { puff: 'Snow puff', wolf: 'Frost wolf', owl: 'Ice owl', golem: 'Ice golem', witch: 'Winter witch', king: 'Frost King' },
      names: { spark: 'Spark', shield: 'Shield', torch: 'Torch', ember: 'Ember', twins: 'Twins', blaze: 'Blaze', comet: 'Comet', bash: 'Bash', wildfire: 'Wildfire', fan: 'Fan', wall: 'Ash wall', ring: 'Fire ring', smoke: 'Smoke', kindle: 'Kindle', gust: 'Gust', warmth: 'Hearth' },
    },
    vi: {
      title: 'Bộ Bài Lửa Nhỏ',
      how: ['Chạm vào lá bài để đọc, chạm lần nữa để đánh. Mỗi lượt có 3 năng lượng.', 'Đối thủ luôn cho thấy việc sắp làm. Hãy đỡ đòn hoặc ra tay trước.', 'Sau mỗi trận chọn thêm một lá bài. Trận thứ chín là Vua Băng.'],
      fight: 'Trận',
      hp: 'Máu',
      energy: 'Năng lượng',
      end: 'Hết lượt',
      skip: 'Không lấy',
      take: 'Chọn một lá cho bộ bài',
      idle: 'Chạm vào lá bài để đọc',
      again: 'Chạm lần nữa để đánh',
      tired: 'Không đủ năng lượng',
      blocked: 'Đỡ được',
      piles: 'Còn rút: {a}   Đã đánh: {b}',
      done: 'Vua Băng đã tan!',
      over: 'Ngọn lửa đã tắt',
      does: { hit: '{n} sát thương', bash: 'Sát thương bằng số khiên đang có', burn: '{n} bỏng', fan: 'Nhân đôi vết bỏng', block: '{n} khiên', weak: 'Địch đánh yếu đi một phần tư, {n} lượt', draw: 'Rút {n} lá', heal: 'Hồi {n} máu', power: 'Mỗi đòn +{n} đến hết trận', once: 'Mỗi trận một lần', stronger: 'mạnh thêm' },
      foes: { puff: 'Bông tuyết', wolf: 'Sói băng', owl: 'Cú băng', golem: 'Người đá băng', witch: 'Phù thủy mùa đông', king: 'Vua Băng' },
      names: { spark: 'Tia lửa', shield: 'Khiên', torch: 'Đuốc', ember: 'Than hồng', twins: 'Song hỏa', blaze: 'Bùng cháy', comet: 'Sao băng', bash: 'Húc khiên', wildfire: 'Cháy lan', fan: 'Quạt lửa', wall: 'Tường tro', ring: 'Vòng lửa', smoke: 'Khói mù', kindle: 'Nhen lửa', gust: 'Gió ấm', warmth: 'Bếp ấm' },
    },
  },
  make(ctx) {
    const { rng, fx, sfx, t } = ctx
    const s = start(rng)
    let at = -1
    let busy = false
    let shown = { foe: s.foe.hp, me: s.hp }
    let fly: { id: CardId; x: number; y: number; k: number } | null = null
    let lunge = 0
    let hide = false

    const hud = () => ctx.hud([t.fight, `${s.fight + 1}/${ROAD.length}`], [t.hp, `${s.hp}/${s.max}`], [t.energy, `${s.energy}/${ENERGY}`])
    const say = (n: string, value: number) => n.replace('{n}', String(value))
    // Strength counts only in the fight it was won in, not on the cards offered afterwards.
    const power = () => (s.phase === 'play' ? s.power : 0)
    const about = (id: CardId): string => {
      const c = card(id)
      const out: string[] = []
      if (c.hit) out.push((c.times ? `${c.times} × ` : '') + say(t.does.hit, c.hit + power()))
      if (c.bash) out.push(t.does.bash + (s.phase === 'play' ? ` (${s.block + s.power})` : ''))
      if (c.burn) out.push(say(t.does.burn, c.burn))
      if (c.fan) out.push(t.does.fan)
      if (c.block) out.push(say(t.does.block, c.block))
      if (c.weak) out.push(say(t.does.weak, c.weak))
      if (c.draw) out.push(say(t.does.draw, c.draw))
      if (c.heal) out.push(say(t.does.heal, c.heal))
      if (c.power) out.push(say(t.does.power, c.power))
      if (c.once) out.push(t.does.once)
      return out.join('. ')
    }
    const plan = (): string => {
      const it = intent(s)
      return `${t.foes[s.foe.kind]}: ${[it.hit ? (it.times ? `${it.times} × ` : '') + say(t.does.hit, it.hit) : '', it.block ? say(t.does.block, it.block) : '', it.power ? t.does.stronger : ''].filter(Boolean).join(', ')}`
    }
    hud()
    ctx.after(1, () => ctx.say(plan()))

    const gap = () => Math.min(WIDE + 2, (W - WIDE - 12) / Math.max(1, s.hand.length - 1))
    const spot = (i: number) => W / 2 + (i - (s.hand.length - 1) / 2) * gap()

    const show = (events: Event[], then: () => void) => {
      const step = 200
      ctx.wake(events.length * step + 900)
      events.forEach((e, i) => ctx.after(i * step, () => {
        if (e.kind === 'hit' || e.kind === 'burn') {
          shown.foe = Math.max(0, shown.foe - e.power)
          fx.burst(FOE.x, FOE.y, e.kind === 'burn' ? '#ff8a3c' : '#ffd98a', 14, 170)
          fx.note(e.power ? `−${e.power}` : t.blocked, FOE.x, FOE.y - 44, '#ffffff', e.power ? 28 : 20)
          if (e.kind === 'burn') sfx.noise(180, 0.2, 900)
          else sfx.hit()
        } else if (e.kind === 'hurt') {
          shown.me = Math.max(0, shown.me - e.power)
          lunge = 1
          fx.tween(180, (k) => (lunge = 1 - k))
          fx.note(e.power ? `−${e.power}` : t.blocked, ME.x + 6, ME.y - 48, e.power ? '#ffc0b8' : '#cfe4ff', e.power ? 28 : 20)
          if (e.power) {
            fx.shake(Math.min(8, 2 + e.power / 3))
            sfx.bad()
          } else sfx.drop()
        } else if (e.kind === 'heal') {
          shown.me = s.hp
          fx.note(`+${e.power}`, ME.x + 6, ME.y - 48, '#c9f7c4', 26)
          sfx.good(4)
        } else if (e.kind === 'down') {
          shown.foe = 0
          fx.burst(FOE.x, FOE.y, '#dff3ff', 40, 260)
          sfx.win()
        } else if (e.kind === 'dead') sfx.lose()
        else if (e.kind === 'block' || e.kind === 'foeblock') sfx.tone(420, 90, { type: 'square', vol: 0.12, slide: 360 })
        else sfx.pick()
      }))
      ctx.after(events.length * step + 120, () => {
        shown = { foe: Math.max(0, s.foe.hp), me: Math.max(0, s.hp) }
        busy = false
        hide = false
        hud()
        ctx.wake()
        then()
      })
    }
    const settle = () => {
      if (s.phase === 'won') ctx.end({ won: true, title: t.done, score: ROAD.length, lines: [`${t.hp} ${s.hp}/${s.max}`], delay: 700 })
      else if (s.phase === 'lost') ctx.end({ won: false, title: t.over, score: s.fight, lines: [`${t.fight} ${s.fight + 1}/${ROAD.length}`], delay: 700 })
      else if (s.phase === 'reward') ctx.say(`${t.take}: ${s.offer.map((id) => t.names[id]).join(', ')}`)
    }
    const pick = (i: number) => {
      at = i
      sfx.tap()
      const id = s.hand[i]!
      ctx.say(`${t.names[id]}, ${t.energy.toLowerCase()} ${card(id).cost}. ${about(id)}`)
    }
    const use = (i: number) => {
      if (!playable(s, i)) {
        sfx.bad()
        fx.note(t.tired, W / 2, 440, '#ffd0c8', 18)
        return
      }
      const id = s.hand[i]!
      const x = spot(i)
      const c = card(id)
      const to = c.hit || c.bash || c.burn || c.fan || c.weak ? FOE : ME
      const events = play(s, i, rng)!
      at = -1
      busy = true
      sfx.drop()
      hud()
      const from = fly = { id, x, y: CARD_Y - 16, k: 1 }
      fx.tween(ctx.reduced ? 1 : 170, (k) => Object.assign(from, { x: x + (to.x - x) * k, y: CARD_Y - 16 + (to.y - CARD_Y) * k, k: 1 - k * 0.6 }), () => {
        fly = null
        show(events, settle)
      })
    }
    const finish = () => {
      if (busy || s.phase !== 'play') return
      at = -1
      busy = true
      hide = true
      sfx.tap()
      show(endTurn(s, rng), () => {
        settle()
        if (s.phase === 'play') ctx.say(`${t.hp} ${s.hp}. ${plan()}`)
      })
    }
    const take = (i: number | null) => {
      if (i !== null) {
        sfx.good(6)
        fx.burst(W / 2, 200 + i * ROW, '#ffd98a', 24, 200)
      } else sfx.tap()
      choose(s, i, rng)
      shown = { foe: s.foe.hp, me: s.hp }
      at = -1
      hud()
      ctx.say(plan())
    }
    const buttons = new Buttons().add(t.end, 232, 326, 116, finish, { key: 'e', on: () => !busy && !s.hand.some((_, i) => playable(s, i)), off: () => busy })
    const skip = new Buttons().add(t.skip, W / 2 - 70, 482, 140, () => take(null), { key: 's' })

    const flame = (p: Pen, x: number, y: number, r: number, outer = '#ff7a2e', inner = '#ffd75e') => {
      for (const [k, color, dy] of [[1, outer, 0], [0.55, inner, 0.34]] as const) p.shape(color, (c) => {
        const q = r * k
        const by = y + dy * r
        c.moveTo(x, by - q * 1.35)
        c.bezierCurveTo(x + q * 0.35, by - q * 0.6, x + q * 1.05, by - q * 0.35, x + q * 0.9, by + q * 0.35)
        c.bezierCurveTo(x + q * 0.75, by + q * 1.05, x - q * 0.75, by + q * 1.05, x - q * 0.9, by + q * 0.35)
        c.bezierCurveTo(x - q * 1, by - q * 0.2, x - q * 0.45, by - q * 0.3, x, by - q * 1.35)
      })
    }
    const shield = (p: Pen, x: number, y: number, r: number, color = '#a9ccff') =>
      p.shape(color, (c) => {
        c.moveTo(x - r, y - r * 0.85)
        c.quadraticCurveTo(x, y - r * 0.7, x, y - r * 1.05)
        c.quadraticCurveTo(x, y - r * 0.7, x + r, y - r * 0.85)
        c.bezierCurveTo(x + r, y + r * 0.4, x + r * 0.4, y + r * 0.95, x, y + r * 1.15)
        c.bezierCurveTo(x - r * 0.4, y + r * 0.95, x - r, y + r * 0.4, x - r, y - r * 0.85)
      })
    const sign = (p: Pen, kind: Sign, x: number, y: number, r = 8) => {
      if (kind === 'hit') p.star(x, y, r * 1.25, '#ffcf3d', 4, 0.38)
      else if (kind === 'block') shield(p, x, y, r)
      else if (kind === 'burn') flame(p, x, y, r)
      else if (kind === 'heal') p.heart(x, y, r, '#ff7a86')
      else if (kind === 'draw') {
        p.rect(x - r * 0.9, y - r * 0.7, r * 1.2, r * 1.6, '#c9bfa6', 2)
        p.rect(x - r * 0.4, y - r * 0.95, r * 1.2, r * 1.6, '#fff6e0', 2)
      } else {
        const d = kind === 'power' ? -1 : 1
        p.poly([x, y + d * r, x + r, y, x + r * 0.42, y, x + r * 0.42, y - d * r, x - r * 0.42, y - d * r, x - r * 0.42, y, x - r, y], kind === 'power' ? '#9be37f' : '#c7a6ff')
      }
    }
    /** A row of signs with their numbers, centred on x. */
    const signs = (p: Pen, list: [Sign, string][], x: number, y: number, size: number, color: string) => {
      const wide = list.map(([, text]) => size * 1.15 + text.length * size * 0.6)
      let left = x - (wide.reduce((a, b) => a + b, 0) + (list.length - 1) * size * 0.4) / 2
      list.forEach(([kind, text], i) => {
        sign(p, kind, left + size * 0.5, y, size * 0.5)
        if (text) p.text(text, left + size * 1.15, y + 0.5, size, color, { align: 'left', weight: 800 })
        left += wide[i]! + size * 0.4
      })
    }
    const gains = (id: CardId): [Sign, string][] => {
      const c = card(id)
      const out: [Sign, string][] = []
      if (c.hit) out.push(['hit', `${c.hit + power()}${c.times ? `×${c.times}` : ''}`])
      if (c.bash) out.push(['block', ''], ['hit', ''])
      if (c.burn) out.push(['burn', String(c.burn)])
      if (c.fan) out.push(['burn', '×2'])
      if (c.block) out.push(['block', String(c.block)])
      if (c.weak) out.push(['weak', String(c.weak)])
      if (c.draw) out.push(['draw', String(c.draw)])
      if (c.heal) out.push(['heal', String(c.heal)])
      if (c.power) out.push(['power', String(c.power)])
      return out
    }
    const picture = (p: Pen, id: CardId) => {
      if (id === 'spark') p.star(0, 0, 21, '#ffe08a', 4, 0.34)
      else if (id === 'twins') for (const d of [-1, 1]) p.star(d * 10, d * 6, 14, '#ffe08a', 4, 0.34)
      else if (id === 'shield') shield(p, 0, 0, 15, '#e3efff')
      else if (id === 'bash') {
        shield(p, -5, 0, 14, '#e3efff')
        for (const d of [-1, 0, 1]) p.line([14, d * 9, 23, d * 13], '#ffe08a', 3)
      } else if (id === 'torch') {
        p.line([0, 4, 0, 19], '#5b3a22', 6)
        flame(p, 0, -5, 11)
      } else if (id === 'ember') {
        p.circle(0, 2, 13, '#5a2a22')
        p.circle(0, 2, 8.5, '#ff8a3c')
        p.circle(-2, 0, 4, '#ffe08a')
      } else if (id === 'blaze') flame(p, 0, 4, 17)
      else if (id === 'wildfire') for (const [x, y, r] of [[-15, 6, 9], [15, 6, 9], [0, 2, 13]] as const) flame(p, x, y, r)
      else if (id === 'comet') {
        p.poly([22, -20, 4, 12, -8, 0], '#ff9a4d')
        p.circle(-5, 7, 11, '#ffe08a')
      } else if (id === 'fan') {
        for (let i = -2; i <= 2; i++) p.at(0, 15, () => p.poly([-5, -31, 5, -31, 0, 0], i % 2 ? '#ffe08a' : '#ffb259'), i * 0.33)
      } else if (id === 'wall') {
        for (let r = 0; r < 3; r++) for (let c = 0; c < 3; c++) p.rect(-24 + c * 16 + (r % 2) * 5, -15 + r * 11, 14, 9, '#e3efff', 2)
      } else if (id === 'ring') {
        p.ring(0, 0, 13, '#ffb259', 5)
        for (let i = 0; i < 6; i++) flame(p, Math.cos((i * Math.PI) / 3) * 15, Math.sin((i * Math.PI) / 3) * 15, 5)
      } else if (id === 'smoke') for (const [x, y, r] of [[-11, 5, 10], [10, 5, 11], [0, -6, 12]] as const) p.circle(x, y, r, '#dfe5ee')
      else if (id === 'kindle') {
        p.line([-14, 16, 12, 7], '#5b3a22', 5)
        p.line([14, 16, -12, 7], '#7a5030', 5)
        flame(p, 0, -6, 9)
      } else if (id === 'gust') {
        for (const [x, y, w] of [[-20, -9, 28], [-22, 1, 36], [-14, 11, 26]] as const) p.shape('#ffffff', (c) => {
          c.moveTo(x, y)
          c.quadraticCurveTo(x + w * 0.6, y - 7, x + w, y - 1)
          c.quadraticCurveTo(x + w * 0.6, y - 2, x, y + 3)
        })
      } else {
        p.rect(-20, -13, 40, 31, '#8b4a38', 5)
        p.rect(-12, -5, 24, 23, '#2a1614', 9)
        flame(p, 0, 9, 8)
      }
    }
    const face = (p: Pen, id: CardId, x: number, y: number, k = 1, dim = false) => p.at(x, y, () => {
      const c = card(id)
      const hue = HUES[c.hit || c.bash || c.burn || c.fan ? 0 : c.block ? 3 : 4]!
      const l = -WIDE / 2
      p.rect(l, -TALL / 2, WIDE, TALL, '#0d1220', 11)
      p.rect(l + 2, -TALL / 2 + 2, WIDE - 4, TALL - 4, dim ? '#5b6274' : hue.edge, 9)
      p.rect(l + 5, -TALL / 2 + 5, WIDE - 10, 56, dim ? '#7a8194' : hue.face, 7)
      p.at(0, -18, () => picture(p, id), 0, 0.94)
      p.text(t.names[id], 0, 20, 13.5, '#ffffff', { weight: 700, max: WIDE - 8 })
      signs(p, gains(id), 0, 39, 13, '#ffffff')
      p.circle(l + 12, -TALL / 2 + 12, 12, '#0d1220')
      p.text(c.cost, l + 12, -TALL / 2 + 12.5, 16, '#ffd75e', { weight: 800 })
    }, 0, k)
    const eyes = (p: Pen, gapX: number, y: number, r: number, color = '#1b2646') => {
      for (const d of [-gapX, gapX]) {
        p.circle(d, y, r, color)
        p.circle(d + r * 0.3, y - r * 0.35, r * 0.32, '#ffffff')
      }
    }
    const beast = (p: Pen, kind: FoeKind) => {
      p.oval(0, 66, 56, 11, 'rgb(20 35 70 / 0.35)')
      if (kind === 'puff') {
        for (let i = 0; i < 10; i++) p.circle(Math.cos((i / 10) * 6.283) * 34, 26 + Math.sin((i / 10) * 6.283) * 30, 17, '#d3e8fb')
        p.circle(0, 26, 37, '#f1f9ff')
        eyes(p, 13, 20, 6)
        p.arc(0, 28, 9, 0.3, 2.84, '#5f7fa8', 3)
        for (const d of [-25, 25]) p.circle(d, 32, 6, '#ffc6d0')
      } else if (kind === 'wolf') {
        p.poly([-42, 60, -28, 0, 28, 0, 42, 60], '#7d9cc0')
        for (const d of [-1, 1]) {
          p.poly([d * 34, -4, d * 40, -58, d * 6, -34], '#6b8bb0')
          p.poly([d * 31, -16, d * 35, -46, d * 15, -32], '#c6d9ee')
        }
        p.poly([-40, -14, -22, -40, 22, -40, 40, -14, 16, 28, 0, 36, -16, 28], '#93b0d1')
        p.poly([-22, 0, 0, -12, 22, 0, 12, 26, 0, 32, -12, 26], '#eef5fc')
        for (const d of [-1, 1]) p.poly([d * 8, -11, d * 25, -19, d * 20, -7], '#ffe08a')
        p.oval(0, 14, 7, 5, '#1b2646')
        for (const d of [-8, 8]) p.poly([d - 3, 25, d + 3, 25, d, 34], '#ffffff')
      } else if (kind === 'owl') {
        for (const d of [-1, 1]) p.poly([d * 20, -14, d * 70, -34, d * 60, 6, d * 48, 2, d * 44, 26, d * 34, 20, d * 24, 38], '#a5c4e4')
        p.oval(0, 14, 34, 48, '#e6f1fc')
        for (const d of [-1, 1]) p.poly([d * 10, -30, d * 28, -52, d * 30, -20], '#c3daf0')
        for (const d of [-14, 14]) {
          p.circle(d, -12, 15, '#ffffff')
          p.circle(d, -12, 8, '#f5b32a')
          p.circle(d, -12, 4.5, '#1b2646')
        }
        p.poly([-5, -4, 5, -4, 0, 8], '#e08a2a')
        for (const [x, y] of [[-12, 22], [0, 28], [12, 22], [-7, 40], [7, 40]] as const) p.arc(x, y, 6, 0.4, 2.74, '#9fbbd9', 2.5)
      } else if (kind === 'golem') {
        for (const d of [-1, 1]) {
          p.rect(d * 52 - 14, -22, 28, 60, '#6f98c6', 9)
          p.rect(d * 52 - 16, 26, 32, 26, '#8fb6dc', 9)
          p.rect(d * 20 - 14, 34, 28, 32, '#6f98c6', 7)
        }
        p.rect(-40, -26, 80, 68, '#8fb6dc', 12)
        p.poly([-40, -14, -28, -26, 10, -26, -40, 26], '#b3d1ee')
        p.rect(-25, -62, 50, 42, '#a3c5e6', 9)
        for (const d of [-11, 11]) p.rect(d - 6, -47, 12, 7, '#ffe08a', 2)
        p.line([-9, -30, 9, -30], '#4d76a5', 4)
        p.line([14, -8, 4, 8, 16, 18, 8, 34], '#5f88b8', 3)
      } else if (kind === 'witch') {
        p.poly([-46, 64, -20, -8, 20, -8, 46, 64], '#5d56a6')
        p.poly([-14, 64, 0, 4, 14, 64], '#7d76c9')
        p.circle(0, -20, 21, '#cfe2f5')
        for (const d of [-1, 1]) p.poly([d * 16, -30, d * 30, 14, d * 14, 2], '#eef6ff')
        p.oval(0, -34, 44, 9, '#3c3879')
        p.poly([-24, -36, 6, -88, 14, -78, 24, -36], '#4a4592')
        p.rect(-24, -42, 48, 7, '#9fd4ff', 2)
        eyes(p, 8, -21, 3.6)
        p.arc(0, -13, 6, 0.4, 2.74, '#3c3879', 2.4)
        p.line([54, 62, 50, -28], '#7a5a48', 5)
        p.star(50, -40, 17, '#bfe6ff', 6, 0.42)
      } else {
        p.poly([-62, 66, -44, -18, 44, -18, 62, 66], '#35539c')
        for (let i = -4; i <= 4; i++) p.circle(i * 12, -12 + Math.abs(i) * 3, 11, '#eef6ff')
        p.circle(0, -34, 25, '#b7d3ec')
        p.shape('#ffffff', (c) => {
          c.moveTo(-26, -34)
          c.quadraticCurveTo(-30, 14, 0, 40)
          c.quadraticCurveTo(30, 14, 26, -34)
          c.quadraticCurveTo(0, -14, -26, -34)
        })
        p.poly([-28, -50, -32, -88, -15, -68, 0, -96, 15, -68, 32, -88, 28, -50], '#ffd75e')
        for (const [x, y] of [[-31, -86], [0, -94], [31, -86]] as const) p.circle(x, y, 5, '#8fd0ff')
        for (const d of [-1, 1]) {
          p.line([d * 5, -44, d * 17, -49], '#5f7fa8', 4)
          p.circle(d * 10, -38, 4, '#1b2646')
        }
        p.arc(0, -16, 7, Math.PI + 0.5, -0.5, '#5f7fa8', 3)
      }
    }
    const bar = (p: Pen, x: number, y: number, w: number, now: number, max: number, color: string) => {
      p.rect(x, y, w, 20, '#0d1220', 10)
      if (now > 0) p.rect(x + 2, y + 2, Math.max(12, (w - 4) * Math.min(1, now / max)), 16, color, 8)
      p.text(`${now}/${max}`, x + w / 2, y + 10.5, 14, '#ffffff', { weight: 800 })
    }
    return {
      state: s,
      tap(x, y) {
        if (busy) return
        if (s.phase === 'reward') {
          const row = Math.floor((y - 148) / ROW)
          if (row >= 0 && row < 3 && s.offer[row]) take(row)
          else skip.tap(x, y)
          return
        }
        if (s.phase !== 'play' || buttons.tap(x, y)) return
        const n = s.hand.length
        const left = spot(0) - WIDE / 2
        const i = Math.floor((x - left) / gap())
        if (y > CARD_Y - TALL / 2 - 20 && y < CARD_Y + TALL / 2 + 12 && x >= left && x <= spot(n - 1) + WIDE / 2 && n) {
          const hit = Math.min(n - 1, i)
          if (hit === at) use(hit)
          else pick(hit)
        } else if (at >= 0 && y < 280) use(at)
        else at = -1
      },
      key(key) {
        if (busy) return
        if (s.phase === 'reward') {
          if (key === 'up' || key === 'down' || key === 'left' || key === 'right') {
            at = at < 0 ? 0 : (at + (key === 'down' || key === 'right' ? 1 : 2)) % 3
            const id = s.offer[at]!
            ctx.say(`${t.names[id]}. ${about(id)}`)
          } else if (key === 'ok') {
            if (at >= 0) take(at)
            else at = 0
          } else return skip.key(key)
          return true
        }
        if (s.phase !== 'play') return
        const n = s.hand.length
        if ((key === 'left' || key === 'right') && n) pick(at < 0 ? 0 : (at + (key === 'right' ? 1 : n - 1)) % n)
        else if (key === 'ok') {
          if (at >= 0) use(at)
          else if (n) pick(0)
        } else return buttons.key(key)
        return true
      },
      draw(p) {
        p.still('night', (q) => {
          q.sky('#17213f', '#2f4a78', '#86a9cb')
          const r = new Rng(4)
          for (let i = 0; i < 46; i++) q.circle(r.range(0, W), r.range(0, 190), r.range(0.8, 2), 'rgb(255 255 255 / 0.7)')
          for (let i = 0; i < 9; i++) {
            const x = i * 46 - 6
            const h = r.range(60, 104)
            for (const k of [0, 1, 2]) q.poly([x - 26 + k * 6, 226 - k * h * 0.27, x, 226 - h * 0.45 - k * h * 0.27, x + 26 - k * 6, 226 - k * h * 0.27], k % 2 ? '#284a6b' : '#23415f')
          }
          q.oval(90, 262, 260, 56, '#c5d9ea')
          q.oval(280, 270, 240, 60, '#d9e8f4')
          q.rect(0, 270, W, H, '#e6f0f8')
          q.glow(ME.x, ME.y, 120, '#ffa24d')
          q.rect(0, 388, W, H - 388, '#121a33')
          q.rect(0, 388, W, 3, '#2b3a63')
        })
        if (s.phase === 'reward' && !busy) {
          p.rect(0, 0, W, H, 'rgb(10 14 28 / 0.78)')
          p.text(t.take, W / 2, 112, 20, '#ffffff', { max: 330 })
          s.offer.forEach((id, i) => {
            const y = 148 + i * ROW
            p.rect(14, y, W - 28, ROW - 10, at === i ? '#3d4f82' : '#26335a', 14)
            if (at === i) p.frame(14, y, W - 28, ROW - 10, '#ffffff', 3, 14)
            face(p, id, 60, y + 47, 0.8)
            p.text(t.names[id], 106, y + 24, 18, '#ffffff', { align: 'left', weight: 800 })
            p.lines(about(id), 106, y + 60, 226, 15, '#d5e0f5', { align: 'left', weight: 500 })
          })
          skip.draw(p)
          return
        }
        const alive = shown.foe > 0
        const big = s.foe.kind === 'king'
        if (alive) {
          p.at(FOE.x - lunge * 34, FOE.y + lunge * 26 + (big ? 8 : 0), () => beast(p, s.foe.kind), 0, big ? 1.12 : 1)
          const it = intent(s)
          const list: [Sign, string][] = []
          if (it.hit) list.push(['hit', `${it.hit}${it.times ? `×${it.times}` : ''}`])
          if (it.block) list.push(['block', String(it.block)])
          if (it.power) list.push(['power', String(it.power)])
          if (!hide) {
            const wide = list.reduce((sum, [, text]) => sum + 34 + text.length * 12, 14)
            p.rect(76 - wide / 2, 82, wide, 40, '#f7fbff', 20)
            p.poly([76 + wide / 2 - 16, 116, 76 + wide / 2 + 14, 128, 76 + wide / 2 - 4, 106], '#f7fbff')
            signs(p, list, 76, 102, 20, '#16203c')
          }
          p.text(t.foes[s.foe.kind], FOE.x, 26, 17, '#ffffff', { max: 220 })
          bar(p, FOE.x - 74, 38, 148, shown.foe, s.foe.max, '#4f8fe0')
          const marks: [Sign, string][] = []
          if (s.foe.block) marks.push(['block', String(s.foe.block)])
          if (s.foe.burn) marks.push(['burn', String(s.foe.burn)])
          if (s.foe.weak) marks.push(['weak', String(s.foe.weak)])
          if (s.foe.power) marks.push(['power', String(s.foe.power)])
          if (marks.length) {
            const wide = marks.reduce((sum, [, text]) => sum + 28 + text.length * 10, 12)
            p.rect(FOE.x - wide / 2, 240, wide, 28, '#16203c', 14)
            signs(p, marks, FOE.x, 254, 17, '#ffffff')
          }
        }
        // The flame that is you.
        p.oval(ME.x, ME.y + 32, 26, 6, 'rgb(90 60 40 / 0.3)')
        flame(p, ME.x, ME.y, 32)
        p.at(ME.x, ME.y + 8, () => eyes(p, 9, 0, 4.4, '#5a2414'))
        p.arc(ME.x, ME.y + 15, 6, 0.3, 2.84, '#5a2414', 2.4)
        bar(p, 12, 350, 120, shown.me, s.max, '#d8542f')
        const mine: [Sign, string][] = []
        if (s.block) mine.push(['block', String(s.block)])
        if (s.power) mine.push(['power', String(s.power)])
        if (mine.length) signs(p, mine, 146, 306, 20, '#16203c')
        for (let i = 0; i < ENERGY; i++) {
          p.circle(160 + i * 24, 349, 10, '#16203c')
          if (i < s.energy) flame(p, 160 + i * 24, 350, 7)
        }
        buttons.draw(p)
        const chosen = at >= 0 ? s.hand[at] : undefined
        p.text(chosen ? t.names[chosen] : t.idle, W / 2, chosen ? 406 : 418, chosen ? 16 : 15, chosen ? '#ffd75e' : '#b9c6e6', { weight: chosen ? 800 : 500 })
        if (chosen) p.lines(about(chosen), W / 2, 428, 340, 14.5, '#ffffff', { weight: 500 })
        if (!hide) {
          s.hand.forEach((id, i) => {
            if (i !== at) face(p, id, spot(i), CARD_Y, 1, !playable(s, i))
          })
          if (chosen) {
            face(p, chosen, spot(at), CARD_Y - 14, 1.08, !playable(s, at))
            p.frame(spot(at) - 37, CARD_Y - 74, 74, 120, '#ffffff', 3, 13)
          }
        }
        p.text(t.piles.replace('{a}', String(s.draw.length)).replace('{b}', String(s.discard.length)), W / 2, 604, 14, '#b9c6e6', { weight: 500 })
        if (fly) face(p, fly.id, fly.x, fly.y, fly.k)
      },
    }
  },
})
