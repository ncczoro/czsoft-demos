import { define, Grid, H, HUES, Rng, W, type Pen } from '../../engine/index.ts'
import { awake, COLS, FLOORS, KINDS, next, ROWS, start, towards, turn, type Foe, type Kind, type Step, type Thing } from './rules.ts'

const grid = new Grid(COLS, ROWS, 9, 96, 38)

export default define({
  id: 'dungeon-steps',
  bg: '#171320',
  text: {
    en: {
      title: 'Dungeon Steps',
      how: ['Swipe to take a step, or tap where you want to go. Bump into a monster to hit it.', 'Monsters move only when you do. Tap yourself to wait.', 'Take the stairs ten floors down to win.'],
      floor: 'Floor',
      health: 'Health',
      attack: 'Attack',
      gold: 'Gold',
      won: 'You made it out with the crown!',
      lost: 'The dungeon wins this time',
      things: { potion: '+5 health', sword: '+1 attack', armour: '+3 health for good', gold: 'Gold' },
    },
    vi: {
      title: 'Hầm Ngục Từng Bước',
      how: ['Vuốt để đi một bước, hoặc chạm vào nơi muốn đến. Đâm vào quái để đánh.', 'Quái chỉ đi khi bạn đi. Chạm vào chính mình để đứng chờ.', 'Tìm cầu thang, xuống đủ mười tầng là thắng.'],
      floor: 'Tầng',
      health: 'Máu',
      attack: 'Tấn công',
      gold: 'Vàng',
      won: 'Bạn đã mang vương miện ra ngoài!',
      lost: 'Lần này hầm ngục thắng',
      things: { potion: '+5 máu', sword: '+1 tấn công', armour: '+3 máu tối đa', gold: 'Vàng' },
    },
  },
  make(ctx) {
    const { rng, fx, sfx, t } = ctx
    const s = start(rng)
    // What is on screen glides after what is true.
    let hero = { x: grid.cx(s.at), y: grid.cy(s.at) }
    let from = hero
    let glide = 1
    let old = new Map<number, number>()
    let goal = -1
    let wait = 0
    let lunge: { x: number; y: number } | null = null
    const hud = () => ctx.hud([t.floor, `${s.floor}/${FLOORS}`], [t.health, `${Math.max(0, s.hp)}/${s.max}`], [t.attack, s.attack], [t.gold, s.gold])
    hud()
    const act = (dir: Step | null) => {
      if (s.over) return
      const before = s.at
      const floor = s.floor
      from = hero
      old = new Map(s.foes.map((f) => [f.id, f.at]))
      const hp = s.hp
      const events = turn(s, dir, rng)
      hud()
      lunge = null
      for (const e of events) {
        if (e.kind === 'wall') {
          goal = -1
          sfx.tone(140, 50, { type: 'sine', vol: 0.3 })
          return
        }
        if (e.kind === 'step') sfx.tone(240 + rng.int(40), 35, { type: 'sine', vol: 0.18 })
        else if (e.kind === 'strike') {
          const to = next(before, dir!)
          lunge = { x: grid.cx(to) - grid.cx(before), y: grid.cy(to) - grid.cy(before) }
          sfx.noise(80, 0.35, 700)
          fx.burst(grid.cx(e.at), grid.cy(e.at), e.dead ? '#ffe08a' : '#ffffff', e.dead ? 16 : 6, 150)
          fx.note(`-${e.power}`, grid.cx(e.at), grid.cy(e.at) - 16, '#ffffff', 18)
        } else if (e.kind === 'hurt') {
          sfx.hit()
          fx.shake(5)
          fx.note(`-${e.power}`, grid.cx(s.at), grid.cy(s.at) - 16, '#ff8f8f', 20)
        } else if (e.kind === 'take') {
          if (e.thing !== 'stairs') fx.note(t.things[e.thing], grid.cx(e.at), grid.cy(e.at) - 22, '#ffe9a8', 17)
          sfx.good(e.thing === 'gold' ? 2 : 6)
        } else if (e.kind === 'stairs') {
          sfx.tone(520, 300, { type: 'triangle', vol: 0.4, slide: 180 })
          ctx.say(`${t.floor} ${s.floor}`)
        } else if (e.kind === 'won') ctx.end({ won: true, title: t.won, score: score(), lines: [`${t.gold} ${s.gold}`] })
        else if (e.kind === 'lost') ctx.end({ won: false, title: t.lost, score: score(), lines: [`${t.floor} ${s.floor}`] })
      }
      if (s.hp < hp) ctx.say(`${t.health} ${Math.max(0, s.hp)}`)
      if (s.floor !== floor) {
        hero = from = { x: grid.cx(s.at), y: grid.cy(s.at) }
        old.clear()
        goal = -1
      }
      // Walking stops when there is something to think about.
      if (s.hp < hp || s.foes.some((f) => awake(s, f))) goal = -1
      glide = 0
      fx.tween(110, (k) => {
        glide = k
        hero = { x: from.x + (grid.cx(s.at) - from.x) * k, y: from.y + (grid.cy(s.at) - from.y) * k }
      })
    }
    const score = () => s.gold + (s.floor - 1) * 10 + (s.over === 'won' ? 50 : 0)
    const thing = (p: Pen, kind: Thing, x: number, y: number) => {
      if (kind === 'stairs') {
        p.rect(x - 15, y - 15, 30, 30, '#0d0a14', 4)
        for (let i = 0; i < 4; i++) p.rect(x - 13 + i * 3, y - 12 + i * 6.5, 26 - i * 6, 5, ['#c9bda6', '#a3967f', '#7c705c', '#554b3d'][i]!, 1)
      } else if (kind === 'potion') {
        p.rect(x - 3.5, y - 12, 7, 8, '#cfe4ee', 2)
        p.circle(x, y + 3, 9.5, '#cfe4ee')
        p.circle(x, y + 4, 7.2, HUES[0]!.face)
        p.circle(x - 2.5, y + 1.5, 1.8, '#ffffff')
      } else if (kind === 'sword') {
        p.line([x - 7, y + 8, x + 9, y - 10], '#e6edf7', 5)
        p.line([x - 9, y + 1, x, y + 9], HUES[1]!.face, 4)
        p.line([x - 11, y + 12, x - 6, y + 7], '#7b4b2c', 4)
      } else if (kind === 'armour') {
        p.poly([x - 11, y - 10, x, y - 13, x + 11, y - 10, x + 9, y + 4, x, y + 13, x - 9, y + 4], HUES[3]!.face)
        p.poly([x, y - 13, x + 11, y - 10, x + 9, y + 4, x, y + 13], HUES[3]!.edge)
      } else for (const [dx, dy] of [[-6, 5], [5, 6], [0, -2]] as const) {
        p.circle(x + dx, y + dy, 6.5, '#b97a10')
        p.circle(x + dx, y + dy - 1, 5.4, '#ffd34d')
      }
    }
    const monster = (p: Pen, kind: Kind, x: number, y: number, ready: boolean) => {
      p.oval(x, y + 13, 11, 3.5, 'rgb(0 0 0 / 0.35)')
      if (kind === 'slime') {
        const h = ready ? 17 : 12
        p.shape('#5fc27a', (c) => {
          c.moveTo(x - 14, y + 13)
          c.bezierCurveTo(x - 14, y + 9 - h * 1.6, x + 14, y + 9 - h * 1.6, x + 14, y + 13)
        })
        for (const d of [-5, 5]) p.circle(x + d, y + 7 - h * 0.35, 2.4, '#12301b')
      } else if (kind === 'bat') {
        for (const side of [-1, 1]) p.poly([x, y, x + side * 18, y - 10, x + side * 16, y + 3, x + side * 9, y, x + side * 6, y + 7], '#8d5fc0')
        p.circle(x, y, 8, '#a57ad6')
        for (const d of [-3, 3]) p.circle(x + d, y - 1, 1.9, '#ffe98a')
      } else if (kind === 'bones') {
        p.rect(x - 7, y + 3, 14, 10, '#d9d3c4', 3)
        for (const d of [5, 9]) p.line([x - 6, y + d, x + 6, y + d], '#4a4456', 1.6)
        p.circle(x, y - 5, 10, '#f1ecdf')
        for (const d of [-4, 4]) p.circle(x + d, y - 5, 2.9, '#2b2536')
        p.line([x - 4, y + 2, x + 4, y + 2], '#2b2536', 1.6)
      } else {
        p.rect(x - 15, y - 8, 30, 22, '#b0673f', 8)
        p.circle(x, y - 7, 11, '#c97b4e')
        for (const d of [-4, 4]) p.circle(x + d, y - 9, 2.2, '#ffffff')
        for (const d of [-6, 6]) p.poly([x + d - 2, y - 2, x + d + 2, y - 2, x + d, y - 8], '#ffffff')
        if (ready) p.line([x + 13, y + 4, x + 17, y - 17], '#7b4b2c', 6)
      }
      if (ready) {
        p.circle(x + 12, y - 14, 7, HUES[0]!.face)
        p.text('!', x + 12, y - 13.5, 12, '#ffffff', { weight: 800 })
      }
    }
    return {
      state: s,
      get live() {
        return goal >= 0
      },
      swipe(dir) {
        goal = -1
        act(dir)
      },
      tap(x, y) {
        const cell = grid.at(x, y)
        if (cell < 0) return
        const col = (cell % COLS) - (s.at % COLS)
        const row = Math.floor(cell / COLS) - Math.floor(s.at / COLS)
        if (cell === s.at) return act(null)
        if (Math.abs(col) + Math.abs(row) === 1) return act(col ? (col < 0 ? 'left' : 'right') : row < 0 ? 'up' : 'down')
        const way = towards(s, cell)
        if (way && !s.foes.some((f) => awake(s, f))) {
          goal = cell
          wait = 0
          ctx.wake(50)
        } else if (way) act(way)
        // Out of reach: a step in that direction is what was meant.
        else act(Math.abs(col) > Math.abs(row) ? (col < 0 ? 'left' : 'right') : row < 0 ? 'up' : 'down')
      },
      key(key) {
        if (key === 'ok') act(null)
        return key === 'ok'
      },
      update(dt) {
        if (goal < 0) return
        wait -= dt
        if (wait > 0) return
        wait = 0.12
        const way = towards(s, goal)
        if (way) act(way)
        else goal = -1
        if (s.at === goal) goal = -1
      },
      draw(p) {
        p.rect(0, 0, W, H, '#171320')
        p.rect(grid.x - 5, grid.y - 5, COLS * 38 + 10, ROWS * 38 + 10, '#0f0c17', 10)
        for (let cell = 0; cell < COLS * ROWS; cell++) {
          if (!s.seen[cell]) continue
          const x = grid.left(cell)
          const y = grid.top(cell)
          const r = new Rng(cell * 31 + s.floor * 997)
          if (s.walls[cell]) {
            p.rect(x, y, 38, 38, '#4b415f')
            p.rect(x, y, 38, 27, '#6a5c86')
            p.line([x, y + 13, x + 38, y + 13], '#574a70', 2)
            for (const d of [r.range(8, 16), r.range(24, 32)]) p.line([x + d, y, x + d, y + 13], '#574a70', 2)
            p.line([x + 19, y + 13, x + 19, y + 27], '#574a70', 2)
          } else {
            p.rect(x, y, 38, 38, (cell + Math.floor(cell / COLS)) % 2 ? '#352d45' : '#3a324b')
            if (r.chance(0.25)) p.circle(x + r.range(8, 30), y + r.range(8, 30), 2, '#2b2439')
          }
        }
        for (const [cell, kind] of s.things) if (s.seen[cell]) thing(p, kind, grid.cx(cell), grid.cy(cell))
        for (const f of s.foes) if (awake(s, f)) foe(p, f)
        const jab = lunge && glide < 1 ? Math.sin(glide * Math.PI) * 0.5 : 0
        const x = hero.x + (lunge?.x ?? 0) * jab
        const y = hero.y + (lunge?.y ?? 0) * jab
        p.clip(grid.x, grid.y, COLS * 38, ROWS * 38, 6, () => p.fade(0.35, () => p.glow(x, y, 120, '#ffcf87')))
        p.oval(x, y + 14, 11, 3.5, 'rgb(0 0 0 / 0.35)')
        p.rect(x - 8, y - 2, 16, 16, HUES[3]!.face, 5)
        p.circle(x, y - 7, 9.5, '#ffd9b0')
        p.arc(x, y - 8, 9.5, Math.PI, 0, '#c9d3e3', 5)
        for (const d of [-3.4, 3.4]) p.circle(x + d, y - 5.5, 1.5, '#241a2c')
        p.line([x + 9, y + 7, x + 15, y - 9], '#e6edf7', 3.4)
        // Health where the eyes are.
        p.rect(20, 34, 320, 18, 'rgb(255 255 255 / 0.12)', 9)
        p.rect(20, 34, Math.max(0, 320 * (s.hp / s.max)), 18, s.hp <= 3 ? HUES[0]!.face : HUES[2]!.face, 9)
        p.text(`${Math.max(0, s.hp)} / ${s.max}`, W / 2, 43.5, 13, '#ffffff')
        const names = [...new Set(s.foes.filter((f) => awake(s, f)).map((f) => f.kind))]
        names.forEach((kind, i) => {
          const at = 44 + i * 82
          monster(p, kind, at, 560, false)
          for (let n = 0; n < KINDS[kind].hurt; n++) p.poly([at + 22 + n * 9, 566, at + 26 + n * 9, 552, at + 30 + n * 9, 566], '#ff8f8f')
        })
      },
    }
    function foe(p: Pen, f: Foe) {
      const was = old.get(f.id) ?? f.at
      const x = grid.cx(was) + (grid.cx(f.at) - grid.cx(was)) * glide
      const y = grid.cy(was) + (grid.cy(f.at) - grid.cy(was)) * glide
      monster(p, f.kind, x, y, f.ready && (f.kind === 'slime' || f.kind === 'ogre'))
      for (let i = 0; i < KINDS[f.kind].hp; i++) p.rect(x - KINDS[f.kind].hp * 2.5 + i * 5, y - 20, 4, 4, i < f.hp ? '#ff8f8f' : 'rgb(255 255 255 / 0.25)', 1)
    }
  },
})
