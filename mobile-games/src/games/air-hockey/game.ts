import { define, H, HUES, W, word, type Pen } from '../../engine/index.ts'
import { aim, B, EASY, GOAL, HARD, L, MALLET, MID, mind, PUCK, R, start, step, T, think, winner } from './rules.ts'

/** The mallet stands this far ahead of the finger, so the hand does not hide it. */
const AHEAD = 34
const TINT = [3, 1] as const
const PUSH: Record<string, [side: 0 | 1, x: number, y: number]> = {
  left: [0, -1, 0],
  right: [0, 1, 0],
  up: [0, 0, -1],
  down: [0, 0, 1],
  a: [1, -1, 0],
  d: [1, 1, 0],
  w: [1, 0, -1],
  s: [1, 0, 1],
}

export default define({
  id: 'air-hockey',
  bg: '#16304f',
  text: {
    en: {
      title: 'Air Hockey',
      how: ['Move your mallet with a finger and knock the puck into the far goal.', 'Two people can share one phone, one at each end.', 'First to five goals wins.'],
      options: ['Easy', 'Hard', 'Two players'],
      sides: ['Blue', 'Yellow'],
      goal: 'Goal!',
      reset: 'New puck',
    },
    vi: {
      title: 'Khúc Côn Cầu Bàn',
      how: ['Dùng ngón tay đẩy vợt, đánh bóng dẹt vào khung thành bên kia.', 'Hai người chơi chung một máy, mỗi người một đầu.', 'Ai ghi năm bàn trước sẽ thắng.'],
      options: ['Dễ', 'Khó', 'Hai người'],
      sides: ['Xanh', 'Vàng'],
      goal: 'Vào!',
      reset: 'Giao bóng lại',
    },
  },
  make(ctx) {
    const { rng, sfx, fx, lang, t } = ctx
    const s = start()
    const people = ctx.option === 2
    const skill = ctx.option ? HARD : EASY
    const robot = mind(1)
    const names = people ? t.sides : [word(lang, 'you'), word(lang, 'ai')]
    const hands: (number | null)[] = [null, null]
    const held = new Set<string>()
    const trail: { x: number; y: number }[] = []
    let shout = { text: '', side: 0, left: 0 }
    const hud = () => ctx.hud([names[0]!, s.score[0]], [names[1]!, s.score[1]])
    hud()
    const sideAt = (y: number): 0 | 1 => (people && y < MID ? 1 : 0)
    const lead = (side: 0 | 1, x: number, y: number) => aim(s, side, x, y + (side ? AHEAD : -AHEAD))
    const top = (p: Pen, side: 0 | 1, draw: () => void) => (side && people ? p.at(W, H, draw, Math.PI) : draw())
    return {
      state: s,
      live: true,
      down(x, y, finger) {
        const side = sideAt(y)
        if (hands[side] !== null) return
        hands[side] = finger
        lead(side, x, y)
      },
      move(x, y, finger) {
        const side = hands.indexOf(finger)
        if (side >= 0) lead(side as 0 | 1, x, y)
      },
      up(_x, _y, finger) {
        const side = hands.indexOf(finger)
        if (side >= 0) hands[side] = null
      },
      key(key) {
        const push = PUSH[key]
        if (!push || (push[0] && !people)) return false
        held.add(key)
        return true
      },
      keyup: (key) => void held.delete(key),
      update(dt) {
        for (const key of held) {
          const [side, x, y] = PUSH[key]!
          const m = s.mallets[side]
          aim(s, side, m.tx + x * 560 * dt, m.ty + y * 560 * dt)
        }
        if (!people) think(s, 1, skill, robot, dt, rng)
        shout.left = Math.max(0, shout.left - dt)
        trail.push({ x: s.puck.x, y: s.puck.y })
        if (trail.length > 7) trail.shift()
        for (const e of step(s, dt, [1700, people ? 1700 : skill.speed])) {
          if (e.kind === 'goal') {
            trail.length = 0
            fx.burst(180, e.side ? B - 6 : T + 6, HUES[TINT[e.side]]!.light, 36, 260)
            if (e.side && !people) sfx.bad()
            else sfx.good(7)
            shout = { text: t.goal, side: e.side, left: 1.1 }
            hud()
            ctx.say(`${t.goal} ${names[0]} ${s.score[0]}, ${names[1]} ${s.score[1]}`)
            const won = winner(s)
            if (won !== null) ctx.end({ won: people ? undefined : won === 0, title: people ? `${t.sides[won]} ${word(lang, 'wins')}` : undefined, lines: [`${s.score[0]} : ${s.score[1]}`], delay: 900 })
          } else if (e.kind === 'reset') {
            trail.length = 0
            shout = { text: t.reset, side: 0, left: 1.1 }
          } else {
            const vol = Math.min(0.55, 0.08 + e.power / 1400)
            if (e.kind === 'hit') {
              sfx.tone(520, 45, { type: 'square', vol: vol * 0.5, slide: 380 })
              if (e.power > 320) fx.burst(e.x, e.y, '#ffffff', 6, 120)
            } else sfx.tone(300, 40, { type: 'sine', vol })
          }
        }
      },
      draw(p) {
        p.still('table', (q) => {
          q.rect(0, 0, W, H, '#16304f')
          q.rect(L - 8, T - 8, R - L + 16, B - T + 16, '#8fa9c6', 34)
          q.rect(L, T, R - L, B - T, '#eef5fb', 26)
          for (let x = L + 16; x < R - 8; x += 22) for (let y = T + 16; y < B - 8; y += 22) q.circle(x, y, 1.3, '#cfdeeb')
          for (const [side, y] of [[1, T], [0, B]] as const) {
            const hue = HUES[TINT[side]]!
            q.clip(L, T, R - L, B - T, 26, () => {
              q.ring(180, y, GOAL + 20, hue.light, 5)
              q.fade(0.2, () => q.circle(180, y, GOAL + 18, hue.face))
            })
            q.rect(180 - GOAL, side ? 0 : B, GOAL * 2, H - B, '#0c1c30')
            q.rect(180 - GOAL, side ? T - 5 : B - 1, GOAL * 2, 6, hue.face)
          }
          q.rect(L, MID - 2, R - L, 4, '#e0736b')
          q.ring(180, MID, 52, '#e0736b', 4)
        })
        // Large quiet numbers on the table, each to be read from its own end.
        for (const side of people ? ([0, 1] as const) : ([] as const)) top(p, side, () => p.text(s.score[side], 60, MID + 62, 58, side ? '#e9cf9f' : '#b9d2ee', { weight: 800 }))
        if (!ctx.reduced) trail.forEach((d, i) => p.fade(0.05 + i * 0.03, () => p.circle(d.x, d.y, PUCK - 6 + i, '#d8443c')))
        const { puck } = s
        p.circle(puck.x, puck.y + 4, PUCK, 'rgb(20 40 70 / 0.25)')
        p.disc(puck.x, puck.y, PUCK, HUES[0]!)
        p.ring(puck.x, puck.y, PUCK - 6, '#9f2d27', 2.5)
        s.mallets.forEach((m, side) => {
          const hue = HUES[TINT[side]!]!
          p.circle(m.x, m.y + 6, MALLET, 'rgb(20 40 70 / 0.28)')
          p.disc(m.x, m.y, MALLET, hue)
          p.circle(m.x, m.y, MALLET * 0.62, hue.edge)
          p.circle(m.x, m.y - 2, MALLET * 0.55, hue.face)
          p.mark(TINT[side]!, m.x, m.y - 2, 9, '#ffffff')
        })
        if (shout.left > 0) top(p, shout.side as 0 | 1, () => p.fade(Math.min(1, shout.left * 3), () => {
          p.rect(90, MID - 30, 180, 60, 'rgb(12 28 48 / 0.88)', 20)
          p.text(shout.text, 180, MID + 1, 28, '#ffffff', { weight: 800, max: 160 })
        }))
        if (people && s.score[0] + s.score[1] === 0) for (const side of [0, 1] as const) top(p, side, () => p.text(t.sides[side]!, 180, B - 150, 17, '#5f7590', { weight: 600 }))
      },
    }
  },
})
