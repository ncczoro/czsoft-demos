import { clamp, define, H, Rng, W, word, type Pen } from '../../engine/index.ts'
import { DAWN, KINDS, MOST, need, orbit, reach, start, step, take, type Foe, type Power } from './rules.ts'

const CARD = { x: 26, y: 190, w: 308, h: 92, gap: 104 }
const TINT: Record<Power, string> = { spark: '#ffd85c', haste: '#ff9d5c', orbit: '#8fd3ff', pulse: '#c9a2ff', swift: '#7fe0a8', magnet: '#ff8fae', heart: '#ff6b6b' }

export default define({
  id: 'star-keeper',
  bg: '#101c2c',
  text: {
    en: {
      title: 'Star Keeper',
      how: ['Drag anywhere to walk. Your star shoots by itself.', 'Pick up light, choose an upgrade, and hold out for three minutes until dawn.'],
      dawn: 'Dawn in',
      health: 'Health',
      beaten: 'Shadows',
      choose: 'Choose one',
      won: 'The sun is up',
      lost: 'The night was too long',
      names: { spark: 'More sparks', haste: 'Quick sparks', orbit: 'Circling star', pulse: 'Ring of light', swift: 'Light feet', magnet: 'Long reach', heart: 'Big heart' },
      does: {
        spark: 'One more spark with every shot',
        haste: 'Sparks fly more often',
        orbit: 'One more star circles you',
        pulse: 'A ring pushes shadows away',
        swift: 'Walk 10% faster',
        magnet: 'Light comes to you from farther',
        heart: 'One more heart, and three healed',
      },
    },
    vi: {
      title: 'Người Giữ Sao',
      how: ['Kéo tay ở bất kỳ đâu để đi. Ngôi sao sẽ tự bắn.', 'Nhặt ánh sáng, chọn nâng cấp và trụ ba phút đến khi trời sáng.'],
      dawn: 'Trời sáng sau',
      health: 'Máu',
      beaten: 'Bóng tối',
      choose: 'Chọn một',
      won: 'Trời đã sáng',
      lost: 'Đêm nay dài quá',
      names: { spark: 'Thêm tia sáng', haste: 'Bắn nhanh', orbit: 'Sao bay quanh', pulse: 'Vòng sáng', swift: 'Chân nhẹ', magnet: 'Với xa hơn', heart: 'Tim lớn' },
      does: {
        spark: 'Mỗi lần bắn thêm một tia',
        haste: 'Bắn thường xuyên hơn',
        orbit: 'Thêm một ngôi sao bay quanh bạn',
        pulse: 'Vòng sáng đẩy bóng tối ra xa',
        swift: 'Đi nhanh hơn 10%',
        magnet: 'Ánh sáng tự bay đến từ xa hơn',
        heart: 'Thêm một tim và hồi ba tim',
      },
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start()
    // A stick appears wherever the finger lands.
    let stick: { x: number; y: number; dx: number; dy: number } | null = null
    const held = { left: false, right: false, up: false, down: false }
    let cursor = -1
    let shown = ''
    const hud = () => {
      const left = Math.max(0, Math.ceil(DAWN - s.time))
      const text = `${Math.floor(left / 60)}:${String(left % 60).padStart(2, '0')}`
      const now = `${text}|${s.hp}|${s.beaten}`
      if (now === shown) return
      shown = now
      ctx.hud([t.dawn, text], [t.health, `${Math.max(0, s.hp)}/${s.max}`], [t.beaten, s.beaten])
    }
    hud()
    const choose = (i: number) => {
      const power = s.offer?.[i]
      if (!power) return
      take(s, power)
      sfx.good(5)
      fx.note(t.names[power], W / 2, 250, TINT[power], 22)
      cursor = -1
      stick = null
    }
    const cardAt = (x: number, y: number) => {
      const i = Math.floor((y - CARD.y) / CARD.gap)
      return x > CARD.x && x < CARD.x + CARD.w && i >= 0 && (y - CARD.y) % CARD.gap < CARD.h ? i : -1
    }
    const icon = (p: Pen, power: Power, x: number, y: number) => {
      const c = TINT[power]
      if (power === 'spark') for (const d of [-12, 0, 12]) p.star(x + d, y + Math.abs(d) * 0.4, 9, c)
      else if (power === 'haste') for (const d of [-9, 1, 11]) p.line([x + d - 5, y - 10, x + d + 5, y, x + d - 5, y + 10], c, 4)
      else if (power === 'orbit') {
        p.ring(x, y, 15, c, 2)
        p.circle(x, y, 5, c)
        p.star(x + 13, y - 8, 7, '#ffffff')
      } else if (power === 'pulse') for (const r of [6, 12, 18]) p.ring(x, y, r, c, 2.5)
      else if (power === 'swift') {
        for (const d of [-8, 0, 8]) p.line([x - 17, y + d, x - 5 + Math.abs(d) * -0.5, y + d], c, 3)
        p.poly([x - 2, y - 12, x + 17, y, x - 2, y + 12], c)
      } else if (power === 'magnet') {
        p.arc(x, y - 1, 12, 0, Math.PI, c, 8)
        for (const d of [-12, 12]) p.rect(x + d - 4, y - 13, 8, 12, c)
        for (const d of [-12, 12]) p.rect(x + d - 4, y - 16, 8, 6, '#ffffff')
      } else p.heart(x, y, 15, c)
    }
    const foe = (p: Pen, f: Foe, x: number, y: number) => {
      const r = KINDS[f.kind].r
      const body = f.hit ? '#ffffff' : { blob: '#4d3d78', bat: '#7a3550', stone: '#48566e' }[f.kind]
      const look = Math.sign(s.x - f.x) * 2
      p.oval(x, y + r, r * 0.9, r * 0.3, 'rgb(0 0 0 / 0.25)')
      if (f.kind === 'bat') {
        const flap = ctx.reduced ? 0 : Math.sin(s.time * 16 + f.x) * 6
        for (const side of [-1, 1]) p.poly([x, y - 3, x + side * 20, y - 9 - flap, x + side * 16, y + 5 - flap * 0.4, x + side * 6, y + 5], body)
        p.circle(x, y, r * 0.8, body)
      } else if (f.kind === 'stone') p.poly([x - r, y + r * 0.8, x - r * 0.9, y - r * 0.5, x - r * 0.2, y - r, x + r * 0.8, y - r * 0.7, x + r, y + r * 0.8], body)
      else p.shape(body, (c) => {
        const wob = ctx.reduced ? 0 : Math.sin(s.time * 6 + f.y) * 1.5
        c.moveTo(x - r, y + r)
        c.quadraticCurveTo(x - r - 1, y - r - wob, x, y - r - wob)
        c.quadraticCurveTo(x + r + 1, y - r - wob, x + r, y + r)
      })
      for (const side of [-1, 1]) {
        p.circle(x + side * r * 0.36 + look, y - 2, r * 0.24, '#ffe98a')
        p.circle(x + side * r * 0.36 + look * 1.4, y - 2, r * 0.1, '#1b1230')
      }
    }
    return {
      state: s,
      live: true,
      down(x, y) {
        if (!s.offer) stick = { x, y, dx: 0, dy: 0 }
      },
      move(x, y) {
        if (!stick) return
        const dx = x - stick.x
        const dy = y - stick.y
        const long = Math.max(34, Math.hypot(dx, dy))
        stick.dx = dx / long
        stick.dy = dy / long
      },
      up: () => void (stick = null),
      tap(x, y) {
        if (s.offer) choose(cardAt(x, y))
      },
      key(key) {
        if (s.offer) {
          if (key === 'up' || key === 'down') cursor = cursor < 0 ? 0 : (cursor + (key === 'up' ? s.offer.length - 1 : 1)) % s.offer.length
          else if (key === 'ok') choose(Math.max(0, cursor))
          else if (key >= '1' && key <= '3') choose(Number(key) - 1)
          return true
        }
        if (key === 'left' || key === 'right' || key === 'up' || key === 'down') return (held[key] = true)
        return key === 'ok'
      },
      keyup(key) {
        if (key === 'left' || key === 'right' || key === 'up' || key === 'down') held[key] = false
      },
      update(dt) {
        const kx = Number(held.right) - Number(held.left)
        const ky = Number(held.down) - Number(held.up)
        const long = Math.hypot(kx, ky) || 1
        const events = step(s, dt, stick?.dx ?? kx / long, stick?.dy ?? ky / long, rng)
        for (const e of new Set(events)) {
          if (e === 'shot') sfx.tone(760, 40, { type: 'triangle', vol: 0.1, slide: 420 })
          else if (e === 'beaten') sfx.tone(210, 90, { type: 'square', vol: 0.13, slide: 90 })
          else if (e === 'gem') sfx.tone(880 + (s.xp % 8) * 60, 50, { type: 'sine', vol: 0.2 })
          else if (e === 'pulse') sfx.tone(330, 260, { type: 'sine', vol: 0.25, slide: 660 })
          else if (e === 'hurt') {
            sfx.hit()
            fx.shake(7)
            ctx.say(`${t.health} ${Math.max(0, s.hp)}`)
          } else if (e === 'level') {
            sfx.good(4)
            Object.assign(held, { left: false, right: false, up: false, down: false })
            ctx.say(`${t.choose}: ${s.offer!.map((p, i) => `${i + 1} ${t.names[p]}`).join(', ')}`)
          } else if (e === 'dawn') {
            s.foes = []
            ctx.end({ won: true, title: t.won, score: s.beaten, lines: [`${word(lang, 'level')} ${s.level}`], delay: 1200 })
          } else if (e === 'over') ctx.end({ won: false, title: t.lost, score: s.beaten, lines: [`${t.dawn} ${Math.ceil(DAWN - s.time)} s`] })
        }
        hud()
      },
      draw(p) {
        const ox = W / 2 - s.x
        const oy = 330 - s.y
        const dawn = clamp((s.time - DAWN + 25) / 25, 0, 1)
        p.rect(0, 0, W, H, '#16283a')
        if (dawn) p.fade(dawn * 0.75, () => p.rect(0, 0, W, H, '#5c7f77'))
        // The meadow goes on for ever: every square grows from its own number.
        const SIZE = 90
        for (let gx = Math.floor(-ox / SIZE); gx <= (W - ox) / SIZE; gx++) {
          for (let gy = Math.floor(-oy / SIZE); gy <= (H - oy) / SIZE; gy++) {
            const r = new Rng(gx * 7919 + gy * 104729 + 17)
            const x = gx * SIZE + ox
            const y = gy * SIZE + oy
            if ((gx + gy) & 1) p.rect(x, y, SIZE, SIZE, 'rgb(255 255 255 / 0.018)')
            for (let i = 0; i < 3; i++) {
              const tx = x + r.range(8, 82)
              const ty = y + r.range(8, 82)
              if (r.chance(0.2)) {
                p.circle(tx, ty, 3.4, ['#8f7fc4', '#c47f9d', '#7fb0c4'][r.int(3)]!)
                p.circle(tx, ty, 1.3, '#ffe98a')
              } else p.line([tx - 4, ty - 6, tx - 1, ty, tx, ty - 8, tx + 1, ty, tx + 5, ty - 5], '#2c4a55', 1.6)
            }
          }
        }
        p.fade(0.5, () => p.glow(W / 2, 330, 190, '#ffe9a8'))
        for (const gem of s.gems) p.at(gem.x + ox, gem.y + oy, () => p.poly([0, -7, 5, 0, 0, 7, -5, 0], gem.worth > 3 ? '#8ff0c8' : '#ffe27a'), 0, gem.worth > 3 ? 1.35 : 1)
        if (s.wave) p.fade(1 - s.wave / reach(s) / 1.4, () => p.ring(W / 2, 330, s.wave, '#c9a2ff', 7))
        for (const f of [...s.foes].sort((a, b) => a.y - b.y)) foe(p, f, f.x + ox, f.y + oy)
        for (const shot of s.shots) {
          p.line([shot.x + ox, shot.y + oy, shot.x + ox - shot.vx * 0.028, shot.y + oy - shot.vy * 0.028], '#ffb347', 4)
          p.star(shot.x + ox, shot.y + oy, 7, '#fff1b8')
        }
        for (const star of orbit(s)) {
          p.circle(star.x + ox, star.y + oy, 11, 'rgb(143 211 255 / 0.3)')
          p.star(star.x + ox, star.y + oy, 9.5, '#d9f1ff', 5, 0.5, s.turn * 2)
        }
        // The keeper; blinks slowly while nothing can hurt.
        p.fade(s.safe && !ctx.reduced && Math.floor(s.time * 6) % 2 ? 0.45 : 1, () => {
          p.oval(W / 2, 348, 12, 4, 'rgb(0 0 0 / 0.3)')
          p.poly([W / 2 - 11, 346, W / 2, 316, W / 2 + 11, 346], '#e2574c')
          p.circle(W / 2, 318, 9, '#ffd9b0')
          p.poly([W / 2 - 11, 315, W / 2, 296, W / 2 + 11, 315], '#b83a35')
          p.circle(W / 2 - 3, 319, 1.4, '#22151a')
          p.circle(W / 2 + 3, 319, 1.4, '#22151a')
          p.line([W / 2 + 9, 332, W / 2 + 16, 324], '#7b4b2c', 3)
          p.star(W / 2 + 17, 318, 8, '#fff1b8')
        })
        p.rect(0, 0, W, 7, 'rgb(0 0 0 / 0.4)')
        p.rect(0, 0, W * clamp(s.xp / need(s.level), 0, 1), 7, '#8ff0c8')
        for (let i = 0; i < s.max; i++) p.heart(20 + i * 20, 26, 8, i < s.hp ? '#ff6b6b' : 'rgb(255 255 255 / 0.18)')
        if (stick) {
          p.ring(stick.x, stick.y, 34, 'rgb(255 255 255 / 0.3)', 3)
          p.circle(stick.x + stick.dx * 34, stick.y + stick.dy * 34, 15, 'rgb(255 255 255 / 0.45)')
        }
        if (!s.offer) return
        p.rect(0, 0, W, H, 'rgb(8 12 22 / 0.72)')
        p.text(t.choose, W / 2, 150, 26, '#ffffff', { weight: 700 })
        s.offer.forEach((power, i) => {
          const y = CARD.y + i * CARD.gap
          p.rect(CARD.x, y, CARD.w, CARD.h, '#22364d', 16)
          p.frame(CARD.x, y, CARD.w, CARD.h, i === cursor ? '#ffffff' : TINT[power], i === cursor ? 4 : 2, 16)
          p.circle(CARD.x + 46, y + 46, 30, '#14222f')
          icon(p, power, CARD.x + 46, y + 46)
          p.text(t.names[power], CARD.x + 90, y + 27, 19, '#ffffff', { align: 'left', weight: 700 })
          p.text(t.does[power], CARD.x + 90, y + 50, 14, '#c5d3e4', { align: 'left', max: 208 })
          for (let n = 0; n < MOST; n++) p.circle(CARD.x + 95 + n * 15, y + 72, 4.5, n < s.powers[power] ? TINT[power] : n === s.powers[power] ? '#ffffff' : 'rgb(255 255 255 / 0.18)')
        })
      },
    }
  },
})
