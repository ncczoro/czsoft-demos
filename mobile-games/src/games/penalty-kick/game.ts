import { define, easeInOut, easeOut, H, HUES, Rng, W, word, type Pen } from '../../engine/index.ts'
import { EASY, flight, GOAL, goals, HARD, keeper, kicker, KICKS, outcome, record, start, winner, zoneAt, ZONES, type Kick, type Outcome, type Spot } from './rules.ts'

const FEET = { x: 180, y: 520 }
/** Seconds for the ring to close and open once. */
const BEAT = 1.25
const CLOSE = 15

export default define({
  id: 'penalty-kick',
  bg: '#2f7d3f',
  text: {
    en: {
      title: 'Penalty Kick',
      how: ['Tap a spot in the goal, then tap again when the ring is smallest.', 'Then keep goal: watch which way the kicker leans and tap where to dive.', 'Five kicks each. The keeper remembers where you shoot.'],
      options: ['Easy', 'Hard'],
      aim: 'Tap where to shoot',
      time: 'Tap when the ring is small',
      watch: 'Tap where to dive',
      goal: 'Goal!',
      saved: 'Saved!',
      wide: 'Wide!',
      places: ['high left', 'high middle', 'high right', 'low left', 'low middle', 'low right'],
    },
    vi: {
      title: 'Sút Luân Lưu',
      how: ['Chạm vào một điểm trong khung thành, rồi chạm lần nữa khi vòng tròn nhỏ nhất.', 'Sau đó bắt bóng: nhìn hướng nghiêng của người sút rồi chạm nơi muốn bay tới.', 'Mỗi bên năm quả. Thủ môn nhớ chỗ bạn hay sút.'],
      options: ['Dễ', 'Khó'],
      aim: 'Chạm vào nơi muốn sút',
      time: 'Chạm khi vòng tròn nhỏ',
      watch: 'Chạm vào nơi muốn bay tới',
      goal: 'Vào!',
      saved: 'Cản được!',
      wide: 'Ra ngoài!',
      places: ['cao trái', 'cao giữa', 'cao phải', 'thấp trái', 'thấp giữa', 'thấp phải'],
    },
  },
  make(ctx) {
    const { rng, sfx, fx, lang, t } = ctx
    const s = start()
    const skill = ctx.option ? HARD : EASY
    let phase: 'aim' | 'time' | 'watch' | 'fly' | 'show' = 'aim'
    let clock = 0
    let at = -1
    let spot: Spot = { x: 180, y: 190 }
    let shot: { to: Spot; dive: number; is: Outcome; zone: number } | null = null
    let kick: Kick | null = null
    let dive = -1
    const names = [word(lang, 'you'), word(lang, 'ai')]
    const hud = () => ctx.hud([names[0]!, goals(s, 0)], [names[1]!, goals(s, 1)])
    hud()
    const ring = () => Math.abs(Math.cos((clock / BEAT) * Math.PI))
    const strike = (to: Spot, dived: number, zone: number) => {
      shot = { to, dive: dived, is: outcome(to, dived), zone }
      phase = 'fly'
      clock = 0
      sfx.hit()
      sfx.tone(150, 90, { type: 'sine', vol: 0.6, slide: 80 })
    }
    const shoot = () => {
      const to = flight(spot, ring(), rng)
      strike(to, keeper(s.kicked, skill, rng), zoneAt(to))
    }
    const target = (to: Spot) => {
      spot = to
      phase = 'time'
      clock = 0
      sfx.tap()
      ctx.say(t.time)
    }
    const jump = (zone: number) => {
      if (dive >= 0) return
      dive = zone
      sfx.tap()
      ctx.say(t.places[zone]!)
    }
    const settle = () => {
      const { is, zone } = shot!
      const mine = s.turn === 0
      record(s, is === 'goal', zone)
      hud()
      if (is === 'goal') fx.shake(3)
      if ((is === 'goal') === mine) {
        sfx.good(8)
        fx.burst(shot!.to.x, Math.max(120, shot!.to.y), '#ffe08a', 30, 220)
      } else sfx.bad()
      ctx.say(`${t[is]} ${names[0]} ${goals(s, 0)}, ${names[1]} ${goals(s, 1)}`)
      phase = 'show'
      ctx.after(1250, () => {
        const won = winner(s)
        if (won !== null) return ctx.end({ won: won === 0, lines: [`${goals(s, 0)} : ${goals(s, 1)}`] })
        shot = null
        dive = -1
        at = -1
        clock = 0
        if (s.turn) {
          kick = kicker(s.dived, skill, rng)
          phase = 'watch'
          const side = kick.side
          ctx.say(`${t.watch}. ${side < 0 ? '←' : side > 0 ? '→' : '↑'}`)
        } else {
          kick = null
          phase = 'aim'
          ctx.say(t.aim)
        }
      })
    }
    const near = (x: number, y: number) => ZONES.reduce((best, z, i) => (Math.hypot(z.x - x, z.y - y) < Math.hypot(ZONES[best]!.x - x, ZONES[best]!.y - y) ? i : best), 0)
    const inGoal = (x: number, y: number) => x > GOAL.left - 24 && x < GOAL.right + 24 && y > GOAL.top - 40 && y < GOAL.foot + 26

    /** A player seen from behind (or a keeper from the front), feet at 0,0. */
    const person = (p: Pen, hue: (typeof HUES)[number], lean: number, step: number, k: number, mark: number, arms = 0) => p.at(0, 0, () => {
      p.line([-7, -34, -9 - step * 8, -2], '#22304a', 9)
      p.line([7, -34, 9 + step * 8, -2], '#22304a', 9)
      p.line([-15, -66, -26 - arms * 6, -44 - arms * 42], hue.edge, 8)
      p.line([15, -66, 26 + arms * 6, -44 - arms * 42], hue.edge, 8)
      p.rect(-17, -76, 34, 46, hue.face, 9)
      p.mark(mark, 0, -54, 9, '#ffffff')
      p.circle(0, -90, 13, '#c98f63')
      p.shape('#3a2618', (c) => c.arc(0, -92, 13.5, Math.PI, 0))
    }, lean, k)
    const football = (p: Pen, x: number, y: number, r: number, turn: number) => p.at(x, y, () => {
      p.circle(0, 0, r, '#ffffff')
      p.star(0, 0, r * 0.5, '#22304a', 5, 0.8, turn)
      for (let i = 0; i < 5; i++) p.circle(Math.cos(turn + i * 1.257) * r * 0.82, Math.sin(turn + i * 1.257) * r * 0.82, r * 0.2, '#22304a')
      p.ring(0, 0, r, '#7d8894', 1)
    })
    return {
      state: s,
      get live() {
        return phase !== 'aim' && phase !== 'show'
      },
      tap(x, y) {
        at = -1
        if (phase === 'time') shoot()
        else if (phase === 'aim' && inGoal(x, y)) target({ x: Math.max(GOAL.left + 8, Math.min(GOAL.right - 8, x)), y: Math.max(GOAL.top + 9, Math.min(GOAL.foot - 12, y)) })
        else if (phase === 'watch' && inGoal(x, y)) jump(near(x, y))
      },
      key(key) {
        if (phase === 'time' && key === 'ok') return shoot(), true
        if (phase !== 'aim' && phase !== 'watch') return key === 'ok'
        const step = { left: -1, right: 1, up: -3, down: 3 }[key]
        if (step) {
          const to = at < 0 ? 4 : at + step
          if (at < 0 || (to >= 0 && to < 6 && (Math.abs(step) === 3 || Math.floor(to / 3) === Math.floor(at / 3)))) at = to
          ctx.say(t.places[at]!)
        } else if (key === 'ok') {
          if (at < 0) at = 4
          else if (phase === 'watch') jump(at)
          else target({ x: ZONES[at]!.x + ((at % 3) - 1) * 12, y: ZONES[at]!.y })
        } else return false
        return true
      },
      update(dt) {
        clock += dt
        // Nobody can wait for ever: the kick goes off by itself.
        if (phase === 'time' && clock > BEAT * 5) shoot()
        if (phase === 'watch' && clock >= skill.time) strike(kick!.ball, dive < 0 ? 4 : dive, dive < 0 ? 4 : dive)
        if (phase === 'fly' && clock > 0.55) settle()
      },
      draw(p) {
        p.still('ground', (q) => {
          q.sky('#1c2b4a', '#2f4a78')
          const r = new Rng(3)
          for (let row = 0; row < 7; row++) for (let i = 0; i < 26; i++) {
            const x = i * 14.6 + (row % 2) * 7
            const y = 24 + row * 13
            q.circle(x, y, 5.4, ['#e5a06a', '#c98f63', '#f0c49a', '#8a5a3c'][r.int(4)]!)
            q.rect(x - 6, y + 4, 12, 9, ['#e5534b', '#4a90e8', '#ffd75e', '#ffffff', '#3fae6a'][r.int(5)]!, 3)
          }
          q.rect(0, 112, W, 20, '#e8edf3')
          for (let i = 0; i < 9; i++) q.rect(i * 40 + 4, 115, 32, 14, ['#4a90e8', '#e5534b', '#3fae6a'][i % 3]!, 3)
          q.rect(0, 132, W, H, '#3f9c50')
          for (let i = 0; i < 8; i++) if (i % 2) q.poly([0, 236 + i * i * 7, W, 236 + i * i * 7, W, 236 + (i + 1) ** 2 * 7, 0, 236 + (i + 1) ** 2 * 7], '#48aa5a')
          q.line([-10, 330, 30, 240, 330, 240, 370, 330], '#e9f7ea', 4)
          q.line([0, 402, W, 402], '#e9f7ea', 4)
          q.oval(180, 528, 22, 6, '#e9f7ea')
          // The net, then the posts.
          const { left, right, top, foot } = GOAL
          q.rect(left, top, right - left, foot - top, 'rgb(20 40 60 / 0.35)')
          for (let x = left; x <= right; x += 13.4) q.line([x, top, x, foot], 'rgb(255 255 255 / 0.4)', 1.2)
          for (let y = top; y <= foot; y += 12.2) q.line([left, y, right, y], 'rgb(255 255 255 / 0.4)', 1.2)
          q.line([left, foot + 2, left, top, right, top, right, foot + 2], '#ffffff', 8)
        })
        // The score as five places each: a tick, a cross, or still open.
        s.marks.forEach((list, side) => {
          const from = Math.max(0, list.length - KICKS)
          const x0 = side ? 212 : 24
          p.rect(x0 - 14, 44, 152, 32, 'rgb(12 22 40 / 0.82)', 16)
          p.circle(x0 + 3, 60, 13, HUES[side ? 1 : 3]!.face)
          p.mark(side ? 1 : 3, x0 + 3, 60, 7, '#ffffff')
          for (let i = 0; i < KICKS; i++) {
            const x = x0 + 30 + i * 23.5
            const in_ = list[from + i]
            p.circle(x, 60, 10, in_ === undefined ? 'rgb(255 255 255 / 0.22)' : in_ ? '#2f9e5a' : '#c23a32')
            if (in_ === true) p.line([x - 5, 60, x - 1, 64, x + 6, 56], '#ffffff', 3)
            if (in_ === false) {
              p.line([x - 4, 56, x + 4, 64], '#ffffff', 3)
              p.line([x + 4, 56, x - 4, 64], '#ffffff', 3)
            }
          }
        })
        const mine = shot ? s.turn === (phase === 'show' ? 1 : 0) : s.turn === 0
        const k = phase === 'fly' ? Math.min(1, clock / 0.55) : phase === 'show' ? 1 : 0
        // The keeper: on his line, or on his way to where he dives.
        const to = shot ? ZONES[shot.dive]! : null
        const go = to ? easeOut(Math.min(1, k * 1.25)) : 0
        const side = to ? Math.sign(to.x - 180) : 0
        const kx = to ? 180 + (to.x - 180) * go * 0.82 : 180 + (ctx.reduced ? 0 : Math.sin(clock * 3) * 5)
        const ky = to ? 238 - go * (to.y < 183 ? 34 : side ? 6 : 0) : 238
        p.oval(kx, 240, 24, 5, 'rgb(10 40 20 / 0.35)')
        p.at(kx, ky, () => person(p, HUES[mine ? 1 : 3]!, side * go * (to!?.y < 183 ? 0.95 : 1.25), 0, 0.92, mine ? 1 : 3, to ? go : 0.35))
        // Where to shoot or dive.
        if (phase === 'aim' || phase === 'watch') {
          ZONES.forEach((z, i) => {
            const on = at === i || dive === i
            p.ring(z.x, z.y, 17, on ? '#ffd75e' : 'rgb(255 255 255 / 0.65)', on ? 5 : 2.5)
          })
        }
        if (phase === 'time') {
          p.ring(spot.x, spot.y, CLOSE + ring() * 44, ring() < 0.16 ? '#8dff9d' : '#ffffff', 5)
          p.circle(spot.x, spot.y, 5, '#ffd75e')
          p.ring(spot.x, spot.y, CLOSE, '#ffd75e', 3)
        }
        // The kicker runs up; the lean of the body is the hint.
        const run = phase === 'watch' ? Math.min(1, clock / skill.time) : shot ? 1 : 0
        const lean = kick && phase === 'watch' ? kick.side * 0.3 * easeInOut(Math.max(0, Math.min(1, (run - 0.25) / 0.3))) : 0
        const px = 122 + run * 22
        p.oval(px, 566 - run * 14, 30, 7, 'rgb(10 40 20 / 0.35)')
        p.at(px, 566 - run * 14, () => person(p, HUES[mine ? 3 : 1]!, lean, phase === 'watch' ? Math.sin(clock * 16) * 0.6 : shot ? 0.9 : 0, 1.45, mine ? 3 : 1))
        let ball = { x: FEET.x, y: FEET.y, r: 15 }
        if (shot) {
          const e = easeOut(k)
          const stop = shot.is === 'saved' && phase === 'show'
          ball = { x: FEET.x + (shot.to.x - FEET.x) * e, y: FEET.y + (shot.to.y - FEET.y) * e - Math.sin(k * Math.PI) * 34, r: 15 - e * 6 }
          if (stop) ball.y = Math.min(ball.y, ky - 20)
        } else p.oval(ball.x, ball.y + 13, 13, 4, 'rgb(10 40 20 / 0.35)')
        football(p, ball.x, ball.y, ball.r, k * 9)
        if (phase === 'show') {
          p.rect(70, 300, 220, 62, 'rgb(12 22 40 / 0.9)', 20)
          p.text(t[shot!.is], W / 2, 332, 32, shot!.is === 'goal' ? '#ffe07a' : '#ffffff', { weight: 800, max: 200 })
        } else if (phase !== 'fly') {
          const text = phase === 'aim' ? t.aim : phase === 'time' ? t.time : t.watch
          p.rect(40, 594, 280, 34, 'rgb(12 22 40 / 0.72)', 17)
          p.text(text, W / 2, 611.5, 16, '#ffffff', { weight: 600, max: 262 })
        }
      },
    }
  },
})
