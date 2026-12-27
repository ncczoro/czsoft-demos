import { Buttons, define, H, HUES, W, type Pen } from '../../engine/index.ts'
import { bonus, buy, comeBack, cost, HELPERS, makes, moveOn, newStars, nextStep, perTap, rate, restore, STEPS, tap, work, type Helper, type State } from './rules.ts'

const LIST = 296
const ROW = 50
const LOAF = { x: 180, y: 158, r: 74 }

export default define({
  id: 'idle-bakery',
  bg: '#4a2c22',
  text: {
    en: {
      title: 'Idle Bakery',
      how: ['Tap the loaf to bake. Buy helpers and they bake for you.', 'The bakery goes on for up to eight hours while you are away.', 'Earn stars by opening a new bakery: each adds 10%.'],
      bread: 'Loaves',
      second: 'Per second',
      stars: 'Stars',
      names: { oven: 'Oven', baker: 'Baker', stall: 'Market stall', bike: 'Delivery bike', shop: 'Corner shop', train: 'Bread train' },
      more: '×10',
      open: 'New bakery',
      sure: 'Tap again for',
      away: 'While you were away',
      double: 'doubles at',
      units: ['', 'K', 'M', 'B', 'T', 'Qa', 'Qi'],
      point: '.',
    },
    vi: {
      title: 'Tiệm Bánh Tự Chạy',
      how: ['Chạm vào ổ bánh để nướng. Mua người và máy để nướng thay bạn.', 'Khi bạn đi vắng, tiệm vẫn chạy tối đa tám giờ.', 'Mở tiệm mới để nhận sao: mỗi sao thêm 10%.'],
      bread: 'Ổ bánh',
      second: 'Mỗi giây',
      stars: 'Sao',
      names: { oven: 'Lò nướng', baker: 'Thợ bánh', stall: 'Sạp chợ', bike: 'Xe giao bánh', shop: 'Tiệm góc phố', train: 'Tàu chở bánh' },
      more: '×10',
      open: 'Mở tiệm mới',
      sure: 'Chạm lần nữa để nhận',
      away: 'Khi bạn đi vắng',
      double: 'gấp đôi ở mốc',
      units: ['', ' nghìn', ' triệu', ' tỷ', ' nghìn tỷ', ' triệu tỷ', ' tỷ tỷ'],
      point: ',',
    },
  },
  make(ctx) {
    const { fx, sfx, t } = ctx
    const s: State = restore(ctx.load<unknown>('bakery', {}), Date.now())
    const home = comeBack(s, Date.now())
    let ten = false
    let sure = 0
    let since = 0
    let squash = 0
    let at = -1
    let note = home.seconds > 60 && home.bread >= 1 ? 6 : 0
    let shown = ''
    const short = (n: number): string => {
      const step = n < 1000 ? 0 : Math.min(t.units.length - 1, Math.floor(Math.log10(n) / 3))
      const v = n / 1000 ** step
      return (step || (n < 10 && n % 1) ? v.toFixed(v < 10 ? 2 : v < 100 ? 1 : 0).replace('.', t.point) : String(Math.floor(v))) + t.units[step]
    }
    const save = () => {
      s.at = Date.now()
      ctx.save('bakery', s)
    }
    const hud = () => {
      const now = `${short(s.bread)}|${short(rate(s))}|${s.stars}`
      if (now === shown) return
      shown = now
      ctx.hud([t.bread, short(Math.floor(s.bread))], [t.second, short(rate(s))], [t.stars, s.stars])
    }
    hud()
    const bake = (x: number, y: number) => {
      const loaves = tap(s)
      squash = 1
      sfx.tone(300 + (s.taps % 6) * 26, 60, { type: 'sine', vol: 0.25 })
      fx.note(`+${short(loaves)}`, x + ((s.taps * 37) % 50) - 25, y - 40, '#ffe9b8', 20)
      if (s.taps % 4 === 0) fx.burst(x, y, '#ffd99a', 5, 100)
      hud()
    }
    const shop = (i: number) => {
      const h = HELPERS[i]
      if (!h) return
      if (!buy(s, h, ten ? 10 : 1)) return sfx.bad()
      const n = s.own[h]
      const grew = STEPS.includes(n)
      if (grew) sfx.good(9)
      else sfx.pick()
      if (grew) fx.note('×2', 60, LIST + i * ROW + 20, '#ffffff', 26)
      ctx.say(`${t.names[h]} ${n}. ${t.second} ${short(rate(s))}`)
      save()
      hud()
    }
    const open = () => {
      if (!sure) {
        sure = 3
        ctx.say(`${t.sure} ${newStars(s)} ★`)
        return
      }
      if (!moveOn(s)) return
      sure = 0
      sfx.win()
      for (let i = 0; i < 5; i++) fx.burst(50 + i * 65, 160, HUES[i]!.light, 16, 220)
      save()
      hud()
    }
    const buttons = new Buttons()
      .add(t.more, 12, 238, 74, () => void (ten = !ten), { key: 'x', on: () => ten })
      .add(t.open, 206, 238, 142, open, { key: 'n', off: () => newStars(s) < 1 })
    const icon = (p: Pen, h: Helper, x: number, y: number) => {
      if (h === 'oven') {
        p.rect(x - 14, y - 12, 28, 25, '#5d6673', 4)
        p.rect(x - 10, y - 3, 20, 12, '#ff9d3c', 2)
        p.oval(x, y + 5, 6, 3, '#ffe08a')
        for (const d of [-7, 0, 7]) p.circle(x + d, y - 7.5, 1.8, '#ffffff')
      } else if (h === 'baker') {
        p.circle(x, y + 1, 9, '#ffd9b0')
        p.rect(x - 9, y - 11, 18, 7, '#ffffff', 2)
        for (const d of [-6, 0, 6]) p.circle(x + d, y - 12, 5, '#ffffff')
        for (const d of [-3, 3]) p.circle(x + d, y + 1, 1.3, '#3d2a20')
        p.rect(x - 9, y + 9, 18, 6, '#ffffff', 2)
      } else if (h === 'stall') {
        p.rect(x - 13, y + 1, 26, 12, '#a8683f', 1)
        for (let i = 0; i < 4; i++) p.rect(x - 15 + i * 7.5, y - 11, 7.5, 11, i % 2 ? '#ffffff' : HUES[0]!.face, 1)
      } else if (h === 'bike') {
        for (const d of [-9, 9]) p.ring(x + d, y + 6, 6, '#e8eef5', 2.4)
        p.line([x - 9, y + 6, x - 2, y - 3, x + 7, y - 3, x + 9, y + 6, x + 5, y - 9], HUES[2]!.light, 2.6)
        p.rect(x - 14, y - 11, 12, 8, HUES[1]!.face, 2)
      } else if (h === 'shop') {
        p.rect(x - 14, y - 7, 28, 20, '#f1dcb8', 1)
        p.rect(x - 16, y - 13, 32, 8, HUES[3]!.face, 2)
        p.rect(x - 11, y - 1, 11, 9, '#8fd3ff')
        p.rect(x + 3, y, 8, 13, '#7b4b2c')
      } else {
        p.rect(x - 16, y - 4, 13, 12, HUES[4]!.face, 2)
        p.rect(x, y - 9, 15, 17, HUES[0]!.face, 3)
        p.rect(x + 5, y - 6, 7, 6, '#dff2ff', 1)
        for (const d of [-13, -6, 3, 11]) p.circle(x + d, y + 10, 3.4, '#2a2f3a')
      }
    }
    return {
      state: s,
      live: true,
      down(x, y) {
        if (Math.hypot(x - LOAF.x, y - LOAF.y) < LOAF.r + 14) bake(x, y)
      },
      tap(x, y) {
        at = -1
        if (note && y > 70) note = 0
        if (buttons.tap(x, y)) return
        if (y >= LIST && y < LIST + ROW * HELPERS.length) shop(Math.floor((y - LIST) / ROW))
      },
      key(key) {
        if (key === 'up' || key === 'down') return (at = at < 0 ? 0 : (at + (key === 'down' ? 1 : HELPERS.length - 1)) % HELPERS.length), true
        if (key === 'ok') return at < 0 ? bake(LOAF.x, LOAF.y) : shop(at), true
        if (key === 'left' || key === 'right') return (at = -1), true
        if (key >= '1' && key <= '6') return shop(Number(key) - 1), true
        return buttons.key(key)
      },
      update(dt) {
        work(s, dt)
        squash = Math.max(0, squash - dt * 6)
        sure = Math.max(0, sure - dt)
        note = Math.max(0, note - dt)
        since += dt
        if (since > 4) {
          since = 0
          save()
        }
        hud()
      },
      draw(p) {
        p.still('room', (q) => {
          q.sky('#8a5138', '#6b3c2c', '#3a211a')
          for (let i = 0; i < 9; i++) q.rect(i * 44 - 10, 0, 3, 232, 'rgb(0 0 0 / 0.08)')
          q.rect(0, 226, W, 8, '#2c1812')
          q.rect(0, 234, W, H, '#3a211a')
        })
        p.fade(0.55, () => p.glow(LOAF.x, LOAF.y, 150, '#ffbf6b'))
        p.at(LOAF.x, LOAF.y, () => {
          p.oval(0, 52, 78, 12, 'rgb(0 0 0 / 0.3)')
          p.oval(0, 8, 84, 48, '#a85f24')
          p.oval(0, 0, 84, 48, '#d98f3f')
          p.oval(-10, -13, 58, 24, '#eab065')
          for (const d of [-42, -12, 18, 47]) p.line([d - 9, -28 + Math.abs(d) * 0.13, d + 7, 6 + Math.abs(d) * 0.05], '#fbe0ae', 8)
        }, 0, 1 + squash * 0.06, 1 - squash * 0.09)
        p.text(`+${short(perTap(s))}`, LOAF.x, 74, 16, '#ffe9b8', { weight: 600 })
        if (s.stars) p.text(`★ +${Math.round((bonus(s) - 1) * 100)}%`, 340, 22, 16, '#ffd34d', { align: 'right' })
        if (note) {
          p.rect(24, 14, 312, 42, 'rgb(20 10 6 / 0.82)', 14)
          p.text(`${t.away}: +${short(home.bread)}`, W / 2, 35, 17, '#ffffff', { max: 294 })
        }
        buttons.draw(p)
        const stars = newStars(s)
        p.text(sure ? `${t.sure} +${stars} ★` : stars ? `+${stars} ★` : `★ ${Math.floor(Math.min(99, (s.total / 250_000) * 100))}%`, 146, 261, 15, sure ? '#ffffff' : '#ffd34d', { max: 112 })
        HELPERS.forEach((h, i) => {
          const y = LIST + i * ROW
          const price = cost(s, h, ten ? 10 : 1)
          const can = s.bread >= price
          p.rect(10, y + 2, W - 20, ROW - 5, can ? '#7a4936' : '#54332a', 12)
          if (can) p.frame(10, y + 2, W - 20, ROW - 5, '#ffc774', 1.5, 12)
          if (at === i) p.frame(8, y, W - 16, ROW - 1, '#ffffff', 3, 13)
          p.rect(16, y + 7, 36, 36, '#2f1c16', 9)
          icon(p, h, 34, y + 25)
          p.text(t.names[h], 60, y + 17, 16, '#ffffff', { align: 'left', max: 150 })
          const step = nextStep(s.own[h])
          p.text(s.own[h] ? `${short(makes(s, h))}/s · ${step ? `${t.double} ${step}` : ''}` : `+${short(makes({ ...s, own: { ...s.own, [h]: 1 } }, h))}/s`, 60, y + 36, 12.5, '#f0cfae', { align: 'left', weight: 500, max: 172 })
          p.text(s.own[h], 248, y + 25, 18, '#ffe9b8', { align: 'right' })
          p.text(short(price), 342, y + 25, 16, can ? '#ffffff' : '#d8a98a', { align: 'right', max: 84 })
        })
      },
    }
  },
})
