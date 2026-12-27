import { PICTURES } from '../../shared/pictures.ts'
import { Buttons, define, easeOut, lerp, W, word, type Pen } from '../../engine/index.ts'
import { COLS, covered, make, open, solve, take, TRAY, type State, type Tile } from './rules.ts'

const TW = 46
const TH = 50
const X = (W - COLS * TW) / 2
const Y = 24
const TRAY_Y = 470
const SLOT = 47

export default define({
  id: 'tile-trio',
  bg: '#2e4636',
  levels: true,
  text: {
    en: {
      title: 'Tile Trio',
      how: ['Tap tiles that nothing covers.', 'Three alike leave the tray. If all seven places fill up, you lose.'],
      left: 'Tiles',
      tray: 'Tray',
      full: 'The tray is full',
    },
    vi: {
      title: 'Gom Bộ Ba',
      how: ['Chạm vào thẻ không bị thẻ khác che.', 'Ba thẻ giống nhau sẽ rời khay. Đầy bảy ô là thua.'],
      left: 'Thẻ',
      tray: 'Khay',
      full: 'Khay đã đầy',
    },
  },
  make(ctx) {
    const { fx, sfx, lang, t } = ctx
    const s = make(ctx.level)
    const history: State[] = []
    const px = (tile: Tile) => X + (tile.x / 2) * TW
    const py = (tile: Tile) => Y + (tile.y / 2) * TH - tile.z * 3
    /** Tiles flying to the tray, and trios on their way out. */
    let flying: { kind: number; x: number; y: number; to: number; k: number }[] = []
    let shown = [...s.tray]
    let tip = -1
    let focus = -1
    const left = () => s.tiles.filter((tile) => !tile.gone).length
    const hud = () => ctx.hud([word(lang, 'level'), ctx.level], [t.left, left()])
    hud()
    const name = (kind: number) => PICTURES[kind]![lang]

    const grab = (i: number) => {
      const tile = s.tiles[i]
      if (!tile) return
      const before: State = { tiles: s.tiles.map((u) => ({ ...u })), tray: [...s.tray] }
      const got = take(s, i)
      if (!got) return sfx.bad()
      history.push(before)
      tip = -1
      hud()
      sfx.pick()
      const fly = { kind: tile.kind, x: px(tile), y: py(tile), to: got.at, k: 0 }
      flying.push(fly)
      fx.tween(190, (k) => (fly.k = easeOut(k)), () => {
        flying = flying.filter((f) => f !== fly)
        shown = [...s.tray]
        if (got.trio) {
          sfx.good(4)
          for (let n = 0; n < 3; n++) fx.burst(slot(got.at - n) + SLOT / 2, TRAY_Y + 30, '#fff2c4', 7)
        } else sfx.drop()
        ctx.say(`${name(tile.kind)}. ${t.tray}: ${s.tray.length}/${TRAY}`)
        if (!left() && !s.tray.length) ctx.end({ won: true, next: true, title: word(lang, 'solved') })
        else if (s.tray.length >= TRAY) ctx.end({ won: false, title: t.full, lines: [`${t.left} ${left()}`] })
      })
    }
    const slot = (i: number) => (W - TRAY * SLOT) / 2 + i * SLOT

    const buttons = new Buttons()
      .add(word(lang, 'undo'), 60, 572, 112, () => {
        if (flying.length) return
        const last = history.pop()!
        s.tiles = last.tiles
        s.tray = last.tray
        shown = [...s.tray]
        tip = -1
        hud()
        sfx.tap()
      }, { key: 'back', off: () => !history.length })
      .add(word(lang, 'hint'), 188, 572, 112, () => {
        const next = solve(s)
        tip = next?.[0] ?? -1
        if (tip < 0) sfx.bad()
        else sfx.pick()
      }, { key: 'h' })

    const card = (p: Pen, kind: number, x: number, y: number, dim = false) => {
      p.rect(x + 1, y + 6, TW - 2, TH - 4, '#6e7f58', 9)
      p.rect(x + 1, y + 1, TW - 2, TH - 3, '#fffaf0', 9)
      p.rect(x + 1, y + TH - 8, TW - 2, 6, '#e3d9c0', 6)
      p.at(x + TW / 2, y + TH / 2 - 2, () => PICTURES[kind]!.draw(p), 0, 1.02)
      if (dim) p.rect(x + 1, y + 1, TW - 2, TH + 1, 'rgb(28 44 34 / 0.5)', 9)
    }

    return {
      state: s,
      tap(x, y) {
        focus = -1
        if (buttons.tap(x, y)) return
        // The topmost tile under the finger.
        for (let i = s.tiles.length - 1; i >= 0; i--) {
          const tile = s.tiles[i]!
          if (!tile.gone && x >= px(tile) && x < px(tile) + TW && y >= py(tile) && y < py(tile) + TH + 2) return grab(i)
        }
      },
      key(key) {
        const free = open(s)
        if (['left', 'right', 'up', 'down'].includes(key) && free.length) {
          // The arrows go to the nearest free tile that way.
          const from = s.tiles[focus]
          if (!from || from.gone) focus = free[0]!
          else {
            const along = (tile: Tile) => (key === 'left' ? from.x - tile.x : key === 'right' ? tile.x - from.x : key === 'up' ? from.y - tile.y : tile.y - from.y)
            const across = (tile: Tile) => Math.abs(key === 'left' || key === 'right' ? tile.y - from.y : tile.x - from.x)
            const next = free.filter((i) => along(s.tiles[i]!) > 0).sort((a, b) => along(s.tiles[a]!) + across(s.tiles[a]!) * 2 - along(s.tiles[b]!) - across(s.tiles[b]!) * 2)[0]
            if (next !== undefined) focus = next
          }
          const tile = s.tiles[focus]!
          ctx.say(`${name(tile.kind)}. ${t.tray}: ${s.tray.filter((k) => k === tile.kind).length}`)
          return true
        }
        if (key === 'ok') return focus >= 0 && grab(focus), true
        return buttons.key(key)
      },
      draw(p) {
        p.still('table', (q) => {
          q.sky('#6c9a78', '#46705a', '#2e4636')
          for (let i = 0; i < 9; i++) q.fade(0.05, () => q.ring(W / 2, 220, 60 + i * 34, '#ffffff', 12))
          q.rect(8, TRAY_Y - 10, W - 16, 82, '#22120a', 18)
          q.rect(8, TRAY_Y - 14, W - 16, 82, '#8a5f3a', 18)
          for (let i = 0; i < TRAY; i++) q.rect(slot(i) + 2, TRAY_Y, SLOT - 4, 54, '#5f3f25', 9)
        })
        s.tiles.forEach((tile, i) => {
          if (tile.gone) return
          card(p, tile.kind, px(tile), py(tile), covered(s.tiles, tile))
          if (i === tip || i === focus) p.frame(px(tile) - 1, py(tile) - 1, TW + 2, TH + 6, i === focus ? '#10151f' : '#ff8a3d', 4, 10)
          if (i === focus) p.frame(px(tile), py(tile), TW, TH + 4, '#ffffff', 2, 9)
        })
        shown.forEach((kind, i) => card(p, kind, slot(i), TRAY_Y))
        for (const f of flying) card(p, f.kind, lerp(f.x, slot(f.to), f.k), lerp(f.y, TRAY_Y, f.k))
        buttons.draw(p)
      },
    }
  },
})
