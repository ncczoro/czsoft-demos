import { Buttons, define, H, Rng, W, word, type Pen } from '../../engine/index.ts'
import { bestBox, BONUS, BONUS_AT, BOXES, over, plan, points, roll, start, total, upper, write, type Box } from './rules.ts'

const ROW = 43
const TOP = 12
const DICE_Y = 424
const dieX = (i: number) => 48 + i * 66
/** Left column: ones to sixes and the bonus. Right column: the seven combinations. */
const place = (i: number) => (i < 6 ? { col: 0, row: i } : { col: 1, row: i - 6 })
const SIDES = ['#2f6fd8', '#c2571a'] as const

export default define({
  id: 'yacht-dice',
  bg: '#1d5b52',
  text: {
    en: {
      title: 'Yacht Dice',
      how: ['Throw up to three times. Tap the dice you want to keep in between.', 'Then tap a box, and tap it again to write the score. Each box is used once.', '63 points on the left side bring 35 more.'],
      options: ['On my own', 'Against the computer', 'Two players'],
      roll: 'Throw',
      write: 'Write',
      hint: ['Throw the dice', 'Tap the dice to keep, or tap a box', 'Tap a box for this throw'],
      wait: 'The computer is thinking',
      bonus: 'Bonus',
      round: 'Round',
      throws: 'Throws',
      kept: 'kept',
      sides: ['Blue', 'Orange'],
      boxes: { ones: 'Ones', twos: 'Twos', threes: 'Threes', fours: 'Fours', fives: 'Fives', sixes: 'Sixes', three: '3 alike', four: '4 alike', house: 'Full house', small: 'Run of 4', large: 'Run of 5', yacht: 'Yacht', chance: 'Any dice' },
    },
    vi: {
      title: 'Xúc Xắc Du Thuyền',
      how: ['Gieo tối đa ba lần. Giữa các lần, chạm vào viên muốn giữ lại.', 'Sau đó chạm vào một ô, chạm lần nữa để ghi điểm. Mỗi ô chỉ dùng một lần.', 'Cột trái đủ 63 điểm được thưởng thêm 35.'],
      options: ['Chơi một mình', 'Đấu với máy', 'Hai người'],
      roll: 'Gieo',
      write: 'Ghi điểm',
      hint: ['Gieo xúc xắc', 'Chạm viên muốn giữ, hoặc chọn một ô', 'Chọn một ô cho lần gieo này'],
      wait: 'Máy đang nghĩ',
      bonus: 'Thưởng',
      round: 'Vòng',
      throws: 'Lượt gieo',
      kept: 'giữ',
      sides: ['Xanh', 'Cam'],
      boxes: { ones: 'Mặt 1', twos: 'Mặt 2', threes: 'Mặt 3', fours: 'Mặt 4', fives: 'Mặt 5', sixes: 'Mặt 6', three: 'Ba giống', four: 'Bốn giống', house: 'Ba và hai', small: 'Dãy bốn', large: 'Dãy năm', yacht: 'Du thuyền', chance: 'Tùy ý' },
    },
  },
  make(ctx) {
    const { rng, fx, sfx, lang, t } = ctx
    const s = start(ctx.option ? 2 : 1)
    const looks = new Rng(rng.int(1e9))
    let at = -1
    let tumble = 0
    let busy = false
    const names = ctx.option === 2 ? t.sides : [word(lang, 'you'), word(lang, 'ai')]
    const robot = () => ctx.option === 1 && s.turn === 1
    const mine = () => s.sheets[s.turn]!
    const hud = () => {
      const round = Object.keys(mine().scores).length + 1
      if (ctx.option) ctx.hud([names[0]!, total(s.sheets[0]!)], [names[1]!, total(s.sheets[1]!)], [t.throws, s.left])
      else ctx.hud([t.round, `${Math.min(13, round)}/13`], [word(lang, 'score'), total(s.sheets[0]!)], [t.throws, s.left])
    }
    hud()
    const open = (i: number) => mine().scores[BOXES[i]!] === undefined

    const toss = (then?: () => void) => {
      if (busy && !then) return
      if (!roll(s, rng)) return sfx.bad()
      busy = true
      at = -1
      tumble = ctx.reduced ? 0.05 : 0.55
      for (let i = 0; i < 5; i++) sfx.tone(180 + looks.int(160), 40, { type: 'square', vol: 0.12, at: i * 0.07 })
      ctx.wake(900)
      ctx.after(tumble * 1000, () => {
        busy = false
        hud()
        ctx.say(s.dice.join(', '))
        if (BOXES.some((b, i) => open(i) && points(s.dice, b) === 50)) {
          sfx.good(9)
          fx.burst(W / 2, DICE_Y, '#ffe08a', 40, 260)
        }
        then?.()
      })
    }
    const mark = (box: Box) => {
      const side = s.turn
      const before = upper(mine()) >= BONUS_AT
      const got = write(s, box)
      if (got === null) return sfx.bad()
      const { col, row } = place(BOXES.indexOf(box))
      const x = col * 174 + 150
      const y = TOP + row * ROW + 20
      fx.note(`+${got}`, x, y, SIDES[side]!, 26)
      if (got >= 25) {
        sfx.good(8)
        fx.burst(x, y, '#ffe08a', 22, 180)
      } else if (got) sfx.good(3)
      else sfx.bad()
      if (!before && upper(s.sheets[side]!) >= BONUS_AT) {
        fx.note(`+${BONUS}`, 140, TOP + 6 * ROW + 20, '#1f8a4c', 28)
        sfx.win()
      }
      ctx.say(`${ctx.option ? `${names[side]}: ` : ''}${t.boxes[box]}, ${got}. ${word(lang, 'score')} ${total(s.sheets[side]!)}`)
      at = -1
      hud()
      if (over(s)) return finish()
      if (robot()) {
        busy = true
        ctx.after(700, think)
      } else if (ctx.option === 2) ctx.say(names[s.turn]!)
    }
    const think = () => {
      busy = true
      ctx.wake(1200)
      const choose = () => {
        busy = true
        const held = s.left ? plan(mine(), s.dice, s.left) : s.held
        if (s.left && held.some((h) => !h)) {
          s.held = held
          sfx.pick()
          ctx.wake(1000)
          ctx.after(800, () => toss(choose))
          return
        }
        const { box } = bestBox(mine(), s.dice)
        at = BOXES.indexOf(box)
        ctx.wake(1200)
        ctx.after(900, () => {
          busy = false
          mark(box)
        })
      }
      toss(choose)
    }
    const finish = () => {
      const [a, b] = s.sheets.map(total) as [number, number?]
      if (b === undefined) return ctx.end({ score: a, delay: 700 })
      if (ctx.option === 1) return ctx.end({ won: a === b ? undefined : a > b, title: a === b ? word(lang, 'drawn') : undefined, score: a, lines: [`${names[0]} ${a}, ${names[1]} ${b}`], delay: 900 })
      ctx.end({ title: a === b ? word(lang, 'drawn') : `${names[a > b ? 0 : 1]} ${word(lang, 'wins')}`, lines: [`${names[0]} ${a}, ${names[1]} ${b}`], delay: 900 })
    }
    const keep = (i: number) => {
      if (busy || s.left === 3 || !s.left) return
      s.held[i] = !s.held[i]
      if (s.held[i]) sfx.drop()
      else sfx.tap()
      ctx.say(`${s.dice[i]}${s.held[i] ? `, ${t.kept}` : ''}`)
    }
    const pick = (i: number) => {
      if (busy) return
      if (s.left === 3 || !open(i)) return sfx.bad()
      if (at === i) return mark(BOXES[i]!)
      at = i
      sfx.tap()
      ctx.say(`${t.boxes[BOXES[i]!]}, ${points(s.dice, BOXES[i]!)}`)
    }
    const buttons = new Buttons()
      .add(t.roll, 24, 494, 180, () => toss(), { key: 'r', h: 54, on: () => !busy && s.left === 3, off: () => busy || !s.left || s.held.every(Boolean) })
      .add(t.write, 214, 494, 122, () => at >= 0 && pick(at), { key: 'w', h: 54, on: () => !busy && at >= 0, off: () => busy || at < 0 })

    const die = (p: Pen, value: number, x: number, y: number, size: number, turn = 0, color = '#fffdf6') => p.at(x, y, () => {
      const r = size / 2
      p.rect(-r, -r + size * 0.06, size, size, '#b9ad92', size * 0.2)
      p.rect(-r, -r, size, size, color, size * 0.2)
      const d = size * 0.26
      const spots: Record<number, [number, number][]> = {
        1: [[0, 0]],
        2: [[-d, -d], [d, d]],
        3: [[-d, -d], [0, 0], [d, d]],
        4: [[-d, -d], [d, -d], [-d, d], [d, d]],
        5: [[-d, -d], [d, -d], [0, 0], [-d, d], [d, d]],
        6: [[-d, -d], [d, -d], [-d, 0], [d, 0], [-d, d], [d, d]],
      }
      for (const [dx, dy] of spots[value] ?? []) p.circle(dx, dy, size * (value === 1 ? 0.13 : 0.095), value === 1 ? '#c8372d' : '#22262e')
    }, turn)
    return {
      state: s,
      get live() {
        return tumble > 0
      },
      update(dt) {
        tumble = Math.max(0, tumble - dt)
      },
      tap(x, y) {
        if (busy || buttons.tap(x, y)) return
        if (Math.abs(y - DICE_Y) < 42) {
          const i = Math.round((x - 48) / 66)
          if (i >= 0 && i < 5) keep(i)
          return
        }
        const row = Math.floor((y - TOP) / ROW)
        if (row < 0 || row > 6) return
        const i = x < W / 2 ? row : row + 6
        if (x < W / 2 && row === 6) return
        pick(i)
      },
      key(key) {
        if (busy) return
        if (key >= '1' && key <= '5') keep(Number(key) - 1)
        else if (key === 'ok') {
          if (at >= 0) pick(at)
          else toss()
        } else if (key === 'up' || key === 'down' || key === 'left' || key === 'right') {
          if (s.left === 3) return true
          // Goes to the next open box in reading order: down the left side, then the right.
          const step = key === 'down' || key === 'right' ? 1 : 12
          let i = at < 0 ? (step === 1 ? -1 : 13) : at
          do i = (i + step + 13) % 13
          while (!open(i))
          if (i !== at) pick(i)
        } else return buttons.key(key)
        return true
      },
      draw(p) {
        p.still('table', (q) => {
          q.sky('#2a7a6d', '#1d5b52', '#123f39')
          const r = new Rng(8)
          for (let i = 0; i < 220; i++) q.circle(r.range(0, W), r.range(0, H), r.range(0.5, 1.4), 'rgb(255 255 255 / 0.05)')
          q.rect(6, 6, W - 12, 7 * ROW + 40, '#0d302b', 14)
          q.rect(6, 4, W - 12, 7 * ROW + 38, '#fbf5e4', 14)
          for (let row = 0; row < 7; row++) if (row % 2 === 0) q.rect(8, TOP + row * ROW, W - 16, ROW, '#f1e8cd', 4)
          q.line([W / 2, TOP, W / 2, TOP + 7 * ROW], '#d9cca6', 2)
        })
        const two = s.sheets.length === 2
        BOXES.forEach((box, i) => {
          const { col, row } = place(i)
          const left = col * 174 + 10
          const y = TOP + row * ROW + ROW / 2
          if (at === i) {
            p.rect(left - 2, y - ROW / 2 + 1, 170, ROW - 2, '#ffe08a', 8)
            p.frame(left - 2, y - ROW / 2 + 1, 170, ROW - 2, SIDES[s.turn]!, 3, 8)
          }
          if (col === 0) die(p, row + 1, left + 18, y - 1, 27)
          p.text(t.boxes[box], left + (col ? 6 : 40), y + 1, 15.5, '#2b2a24', { align: 'left', weight: 600, max: two ? (col ? 88 : 48) : col ? 116 : 80 })
          s.sheets.forEach((sheet, side) => {
            const x = left + (two ? 110 + side * 40 : 144)
            const done = sheet.scores[box]
            const mineNow = side === s.turn && done === undefined
            if (done !== undefined) p.text(done, x, y + 1, 19, SIDES[side]!, { weight: 800 })
            else if (mineNow) {
              p.frame(x - 18, y - 15, 36, 30, s.left < 3 ? SIDES[side]! : '#cfc29b', 1.6, 7)
              if (s.left < 3 && tumble <= 0) p.text(points(s.dice, box), x, y + 1, 16, points(s.dice, box) ? '#3b3a33' : '#8d8468', { weight: 500 })
            }
          })
        })
        {
          const y = TOP + 6 * ROW + ROW / 2
          p.text(`${t.bonus} ${BONUS}`, 16, y + 1, 15, '#2b2a24', { align: 'left', weight: 600, max: two ? 82 : 100 })
          s.sheets.forEach((sheet, side) => {
            const sum = upper(sheet)
            const x = 10 + (two ? 110 + side * 40 : 138)
            p.text(sum >= BONUS_AT ? `+${BONUS}` : two ? sum : `${sum}/${BONUS_AT}`, x, y + 1, two ? 15 : 16, sum >= BONUS_AT ? '#1f7a45' : '#6d6650', { weight: 700 })
          })
          // Shapes as well as colours tell the two sides apart.
          const ty = TOP + 7 * ROW + 15
          s.sheets.forEach((sheet, side) => {
            const x = two ? 24 + side * 176 : W / 2 - 44
            if (side) p.poly([x, ty - 8, x + 8, ty, x, ty + 8, x - 8, ty], SIDES[1])
            else p.circle(x, ty, 7, SIDES[0])
            p.text(`${two ? names[side]! : word(lang, 'score')}  ${total(sheet)}`, x + 15, ty + 1, 16, SIDES[side]!, { align: 'left', weight: 800, max: 140 })
            if (two && side === s.turn) p.line([x + 14, ty + 12, x + 120, ty + 12], SIDES[side]!, 2.5)
          })
        }
        for (let i = 0; i < 5; i++) {
          const x = dieX(i)
          const spin = tumble > 0 && !(s.held[i] && s.left < 2)
          if (s.left === 3 && !spin) {
            p.rect(x - 27, DICE_Y - 27, 54, 54, 'rgb(255 255 255 / 0.1)', 11)
            p.frame(x - 27, DICE_Y - 27, 54, 54, 'rgb(255 255 255 / 0.25)', 2, 11)
            continue
          }
          if (s.held[i]) p.rect(x - 32, DICE_Y - 32, 64, 78, '#ffd75e', 14)
          die(p, spin ? 1 + Math.floor(looks.next() * 6) : s.dice[i]!, x, DICE_Y - (spin ? Math.abs(Math.sin(tumble * 9 + i)) * 22 : 0), 54, spin ? Math.sin(tumble * 14 + i * 2) * 0.5 : 0)
          if (s.held[i]) p.text(t.kept, x, DICE_Y + 38, 13, '#3b2d06', { weight: 800, max: 58 })
        }
        buttons.draw(p)
        for (let i = 0; i < 3; i++) p.circle(178 - i * 15, 521, 5, i < s.left ? '#ffd75e' : 'rgb(130 130 130 / 0.5)')
        p.text(robot() ? t.wait : t.hint[s.left === 3 ? 0 : s.left ? 1 : 2]!, W / 2, 580, 16, '#e5f4ee', { weight: 500, max: 330 })
      },
    }
  },
})
