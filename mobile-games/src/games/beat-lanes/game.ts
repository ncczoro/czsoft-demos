import { define, H, HUES, Rng, shade, W, word } from '../../engine/index.ts'
import { accuracy, FALL, over, press, start, step } from './rules.ts'
import { pitch } from './songs.ts'

const LINE = 512
const LANE = W / 4
const TINT = [0, 1, 6, 4]
const KEYS: Record<string, number> = { left: 0, down: 1, up: 2, right: 3, d: 0, f: 1, j: 2, k: 3, '1': 0, '2': 1, '3': 2, '4': 3 }

export default define({
  id: 'beat-lanes',
  bg: '#171233',
  levels: true,
  text: {
    en: {
      title: 'Beat Lanes',
      how: ['Tap a lane when its note reaches the line. Your taps play the tune.', 'On a keyboard: the arrows, or D F J K.', 'Five old songs, then the same ones faster.'],
      marks: ['Perfect', 'Great', 'OK', 'Missed'],
      song: 'Song',
      combo: 'In a row',
      hits: 'Notes hit',
      pass: 'Bravo!',
      fail: 'Almost! 60% opens the next song',
    },
    vi: {
      title: 'Phím Nhạc Rơi',
      how: ['Chạm vào cột khi nốt rơi tới vạch. Mỗi lần chạm vang lên giai điệu.', 'Trên bàn phím: các phím mũi tên, hoặc D F J K.', 'Năm bài hát xưa, rồi chơi lại nhanh hơn.'],
      marks: ['Tuyệt đối', 'Rất tốt', 'Được', 'Trượt'],
      song: 'Bài',
      combo: 'Liên tiếp',
      hits: 'Nốt trúng',
      pass: 'Hoan hô!',
      fail: 'Suýt được! Cần 60% để sang bài mới',
    },
  },
  make(ctx) {
    const { sfx, fx, lang, t } = ctx
    const s = start(ctx.level)
    const name = s.song[lang]
    // How brightly each lane is lit, and the last mark shown.
    const lit = [0, 0, 0, 0]
    let shown = { mark: -1, left: 0 }
    let ended = false
    const hud = () => ctx.hud([t.song, ctx.level], [word(lang, 'score'), s.score], [t.combo, s.combo])
    hud()
    ctx.after(1, () => ctx.say(name))
    const hit = (lane: number) => {
      lit[lane] = 1
      const note = press(s, lane)
      if (!note) {
        sfx.tone(130, 50, { type: 'sine', vol: 0.18 })
        return hud()
      }
      // The tune is in the player's hands: a note sounds when it is hit, never by itself.
      const f = pitch(note.midi)
      const ms = Math.max(200, note.long * 950)
      sfx.tone(f, ms, { type: 'triangle', vol: 0.5 })
      sfx.tone(f * 2, ms * 0.6, { type: 'sine', vol: 0.12 })
      shown = { mark: note.mark!, left: 0.7 }
      if (note.mark! < 2) fx.burst(LANE * (lane + 0.5), LINE, HUES[TINT[lane]!]!.light, note.mark ? 6 : 12, 160)
      hud()
    }
    return {
      state: s,
      live: true,
      down(x, y) {
        if (y > 120) hit(Math.max(0, Math.min(3, Math.floor(x / LANE))))
      },
      key(key) {
        const lane = KEYS[key]
        if (lane === undefined) return false
        hit(lane)
        return true
      },
      update(dt) {
        const { missed, bass } = step(s, dt)
        for (const n of bass) sfx.tone(pitch(n.midi), n.long * 900, { type: 'sine', vol: 0.34 })
        if (missed.length) {
          shown = { mark: 3, left: 0.7 }
          hud()
        }
        for (let i = 0; i < 4; i++) lit[i] = Math.max(0, lit[i]! - dt * 5)
        shown.left = Math.max(0, shown.left - dt)
        if (over(s) && !ended) {
          ended = true
          const share = accuracy(s)
          const won = share >= 0.6
          ctx.end({ won, next: won, score: s.score, title: won ? t.pass : t.fail, lines: [`${name}: ${Math.round(share * 100)}%`, `${t.hits} ${s.notes.length - s.counts[3]}/${s.notes.length}`, `${t.combo} ${s.longest}`] })
        }
      },
      draw(p) {
        p.still('stage', (q) => {
          q.sky('#171233', '#2c1f5e', '#47246e')
          const r = new Rng(12)
          for (let i = 0; i < 50; i++) q.circle(r.range(0, W), r.range(0, 430), r.range(0.6, 1.8), 'rgb(255 255 255 / 0.5)')
          for (let i = 0; i < 4; i++) {
            q.rect(i * LANE + 2, 0, LANE - 4, H, i % 2 ? 'rgb(255 255 255 / 0.05)' : 'rgb(255 255 255 / 0.09)')
            q.line([i * LANE, 0, i * LANE, H], 'rgb(255 255 255 / 0.16)', 2)
          }
        })
        p.rect(0, LINE - 3, W, 6, '#ffffff')
        for (let i = 0; i < 4; i++) p.ring(LANE * (i + 0.5), LINE, 19, 'rgb(255 255 255 / 0.75)', 3)
        for (const n of s.notes) {
          if (n.mark !== null && n.mark < 3) continue
          const ahead = n.time - s.time
          if (ahead > FALL || ahead < -0.4) continue
          const y = LINE - (ahead / FALL) * (LINE - 30)
          const x = LANE * n.lane
          const hue = HUES[TINT[n.lane]!]!
          p.fade(n.mark === 3 ? 0.3 : 1, () => {
            // A tail as long as the note sounds.
            const tail = Math.min(Math.max(0, y), (n.long / FALL) * (LINE + 30) * 0.8)
            p.rect(x + LANE / 2 - 5, y - tail, 10, tail, shade(hue.face, -0.35), 5)
            p.tile(x + 9, y - 15, LANE - 18, 26, hue, 9, 5)
            p.mark(TINT[n.lane]!, x + LANE / 2, y - 2, 8, '#ffffff')
          })
        }
        // Missed notes slide away under the pads.
        p.rect(0, LINE + 34, W, H, '#120d28')
        for (let i = 0; i < 4; i++) {
          const hue = HUES[TINT[i]!]!
          const x = i * LANE
          p.tile(x + 6, LINE + 44 + lit[i]! * 4, LANE - 12, 62, lit[i]! > 0.3 ? { face: hue.light, edge: hue.edge, light: '#ffffff' } : hue, 14, 7 - lit[i]! * 4)
          p.mark(TINT[i]!, x + LANE / 2, LINE + 76 + lit[i]! * 4, 13, '#ffffff')
        }
        const k = Math.max(0, Math.min(1, s.time / s.length))
        // The name of the tune stays readable: notes come out from under this strip.
        p.rect(0, 0, W, 62, '#120d28')
        p.rect(20, 14, W - 40, 7, 'rgb(255 255 255 / 0.18)', 3.5)
        p.rect(20, 14, (W - 40) * k, 7, '#ffd75e', 3.5)
        p.text(name, W / 2, 42, 17, '#ffffff', { max: 320 })
        if (s.time < 0) p.text(Math.ceil(-s.time / 0.8), W / 2, 250, 88, '#ffffff', { weight: 800 })
        else if (shown.left > 0) {
          p.fade(Math.min(1, shown.left * 3), () => {
            p.text(t.marks[shown.mark]!, W / 2, 400 - (ctx.reduced ? 0 : (0.7 - shown.left) * 26), 30, ['#ffe07a', '#a9f0c0', '#cfd8ff', '#ff9d94'][shown.mark]!, { weight: 800 })
          })
          if (s.combo >= 5) p.text(`${s.combo}×`, W / 2, 436, 22, '#ffffff', { weight: 700 })
        }
      },
    }
  },
})
