/** How each game is brought into a state worth a picture. Games not listed look good as they start. */
import { Rng } from '../src/engine/rng.ts'
import * as town from '../src/games/island-town/rules.ts'
import * as cards from '../src/games/klondike/rules.ts'
import { solve } from '../src/games/klondike/solve.ts'
import * as fruit from '../src/games/orchard-drop/rules.ts'

export interface Recipe {
  /** Added to the address: level, option, another seed. */
  query?: string
  /** Something worked out here with the game's own rules, handed to `run`. */
  data?: () => unknown
  /** Runs in the page with the game's state. It is sent as text, so it can use nothing from this file. */
  run?: (s: any, game: any, data: any) => void
  /** Then these: tap x y · drag x y x y · hold x y x y · key ArrowLeft · wait ms. Points are in stage units (360 × 640). */
  steps?: string
}

/** A game of klondike, part of the way to the solution. */
function halfway(): unknown {
  const s = cards.deal(new Rng(12))
  for (const { card, to } of solve(s, 20_000)!.slice(0, 34)) {
    for (let n = 0; cards.find(s, card) === null && n < 60; n++) cards.draw(s)
    cards.move(s, card, to)
  }
  while (s.waste.length < 3) cards.draw(s)
  return s
}
/** A basket after 42 drops from side to side. */
function basket(): unknown {
  const rng = new Rng(40)
  const s = fruit.start(rng)
  for (let i = 0; i < 42; i++) {
    fruit.drop(s, 60 + ((i * 97) % 240), rng)
    for (let k = 0; k < 45; k++) fruit.step(s)
  }
  for (let k = 0; k < 120; k++) fruit.step(s)
  return s
}
/** A town with fifteen buildings in good places. */
function settled(): unknown {
  const s = town.start(new Rng(4))
  for (let i = 0; i < 15; i++) {
    const { i: at, cell } = town.best(s)
    town.build(s, at, cell)
  }
  return s
}

export const RECIPES: Record<string, Recipe> = {
  'air-hockey': { steps: 'hold 180 560 190 470; wait 420' },
  'arrow-away': { query: 'level=14' },
  'beat-lanes': {
    query: 'level=3',
    run(s, game) {
      s.notes.slice(0, 14).forEach((n: any) => (n.mark = 0))
      s.time = s.notes[14].time - 0.4
      s.combo = 13
      s.score = 1640
      const hit = () => (s.time >= s.notes[14].time - 0.02 ? game.down(s.notes[14].lane * 90 + 45, 560, 5) : requestAnimationFrame(hit))
      hit()
    },
    steps: 'wait 520',
  },
  'block-garden': {
    run(s) {
      const rows = ['........', '......6.', '.44...66', '.4455..1', '3.455221', '33.52211', '3366.001', '6660700.']
      s.board.splice(0, 64, ...[...rows.join('')].map((c) => (c === '.' ? -1 : Number(c))))
      s.score = 384
    },
    steps: 'wait 200',
  },
  'boarding-call': { query: 'level=9' },
  'brick-light': {
    query: 'level=4',
    run(s) {
      setInterval(() => {
        const low = [...s.balls].sort((a, b) => b.y - a.y)[0]
        if (low) s.x = low.x + Math.sin(s.score) * 22
      }, 8)
    },
    steps: 'key Enter; wait 5200',
  },
  'colour-pour': { query: 'level=18' },
  'comet-patrol': {
    run(s) {
      const rock = (x: number, y: number, size: number, vx: number) => ({ x, y, vx, vy: 26, size, hp: size, seed: x + y, turn: 0.5 })
      s.rocks = [rock(82, 96, 3, 14), rock(262, 60, 2, -12), rock(196, 214, 2, 10), rock(312, 236, 1, -16), rock(60, 292, 1, 12), rock(258, 372, 1, 8)]
      s.saucers.push({ x: 150, y: 40, vx: 40, hp: 3, fire: 1.4 })
      s.due = []
      s.pause = 9
      s.power = 3
      s.shield = true
      s.score = 2150
      s.wave = 6
    },
    steps: 'wait 900',
  },
  'dungeon-steps': {
    query: 'seed=6',
    run(s) {
      s.seen.fill(true)
      s.gold = 38
      s.hp = 7
    },
    steps: 'wait 100',
  },
  'ember-deck': {
    run(s) {
      Object.assign(s.foe, { kind: 'wolf', hp: 27, max: 34, burn: 3, turn: 0 })
      s.hand = ['torch', 'twins', 'wall', 'smoke', 'blaze']
      s.fight = 1
      s.block = 5
      s.hp = 52
    },
    steps: 'tap 180 510; wait 250',
  },
  'five-in-a-row': {
    run({ s }) {
      const rows = ['.........', '.........', '..x......', '...o.o...', '..xxxo...', '...ooxx..', '..o.xo...', '...x.....', '.........', '.........', '.........']
      s.at.splice(0, 99, ...[...rows.join('')].map((c) => ({ x: 0, o: 1 })[c] ?? -1))
      s.last = 5 * 9 + 6
    },
    steps: 'wait 200',
  },
  'garden-pipes': {
    query: 'level=8',
    run(s) {
      const from = s.cols * Math.floor(s.rows * 0.36)
      s.pipes = s.pipes.map((p: number, i: number) => (i < from ? p : s.answer[i]))
    },
    steps: 'wait 200',
  },
  'garden-snake': {
    run(s) {
      const at = (x: number, y: number) => y * 14 + x
      s.body = [at(9, 7), at(8, 7), at(7, 7), at(7, 8), at(7, 9), at(6, 9), at(5, 9), at(4, 9), at(4, 10), at(4, 11), at(4, 12), at(5, 12), at(6, 12), at(7, 12), at(8, 12), at(9, 12), at(10, 12), at(10, 13)]
      s.dir = 'right'
      s.food = at(12, 7)
      s.score = 14
    },
    steps: 'wait 60',
  },
  'idle-bakery': {
    run(s) {
      s.own = { oven: 32, baker: 21, stall: 14, bike: 8, shop: 3, train: 0 }
      s.bread = 187_400
      s.total = 2_600_000
      s.stars = 3
    },
    steps: 'tap 180 150; wait 120; tap 210 170; wait 90; tap 160 160; wait 120',
  },
  'island-town': {
    data: settled,
    run: (s, _, data) => void Object.assign(s, data),
    steps: 'wait 200',
  },
  'kings-table': { steps: 'wait 1700' },
  'klondike': {
    data: halfway,
    run: ({ s }, _, data) => void Object.assign(s, data),
    steps: 'wait 300',
  },
  'lane-rush': {
    run(s) {
      setInterval(() => {
        const next = s.rows.find((row: any) => row.at > s.far - 66)
        if (next) s.lane = next.open
      }, 8)
    },
    steps: 'wait 5200',
  },
  'lantern-line': {
    query: 'level=3',
    run(s) {
      const free = (cell: number) => cell >= 0 && cell < 70 && !s.path.includes(cell)
      const kinds = ['candle', 'beam', 'frost', 'candle', 'candle', 'beam', 'frost', 'candle']
      const spots = s.path.flatMap((cell: number, i: number) => (i % 5 === 2 ? [cell - 1, cell + 1, cell - 7, cell + 7].filter(free).slice(0, 1) : []))
      spots.slice(0, 8).forEach((cell: number, i: number) => s.lamps.set(cell, { kind: kinds[i], level: 1 + (i % 3 === 0 ? 1 : 0), wait: 0, flash: 0, aim: { x: 0, y: 0 } }))
      s.wave = 4
      s.coins = 175
    },
    steps: 'tap 180 588; wait 5600',
  },
  'let-me-out': { query: 'level=26' },
  'letter-hunt': {
    run: (s) => s.words.slice(0, 4).forEach((w: any) => (w.found = true)),
    steps: 'wait 200',
  },
  'mahjong-pairs': { query: 'level=2' },
  'math-sprint': {
    query: 'option=2',
    run(s, game) {
      setInterval(() => game.key(String(s.answer + 1)), 480)
    },
    steps: 'wait 3300',
  },
  'merge-cafe': {
    run(s) {
      const items: Record<number, [0 | 1, number]> = { 0: [0, 3], 1: [0, 1], 3: [1, 2], 5: [1, 4], 6: [0, 2], 7: [0, 2], 9: [1, 1], 10: [1, 3], 12: [0, 5], 13: [1, 2], 16: [0, 1], 18: [1, 5], 20: [0, 4], 22: [1, 1], 23: [0, 3] }
      for (const [cell, [chain, rank]] of Object.entries(items)) s.board[Number(cell)] = { chain, rank }
      s.tips = 46
    },
    steps: 'wait 250',
  },
  'mini-golf': {
    run(s) {
      s.hole = 8
      Object.assign(s, { x: 180, y: 500, strokes: [2, 1, 2, 3, 2, 3, 2, 3, 0] })
    },
    steps: 'tap 150 300; wait 250',
  },
  'night-lights': { query: 'level=26' },
  'nine-mills': {
    run({ s }) {
      s.at.splice(0, 24, 0, 1, 0, -1, 1, -1, 0, -1, 1, 0, 0, -1, 1, 1, -1, -1, 0, -1, -1, 1, -1, -1, 0, 1)
      s.hand = [1, 1]
    },
    steps: 'wait 200',
  },
  'orchard-drop': {
    data: basket,
    run: (s, _, data) => void Object.assign(s, data),
    steps: 'wait 300; hold 150 200 214 200; wait 100',
  },
  'pattern-pairs': {
    query: 'option=2',
    run(s, game) {
      const turn = (i: number) => game.tap(66 + (i % 4) * 76, 85 + Math.floor(i / 4) * 76)
      const kinds = [...new Set<number>(s.cards)]
      for (const kind of kinds.slice(0, 7)) s.cards.forEach((k: number, i: number) => k === kind && turn(i))
      turn(s.cards.indexOf(kinds[8]))
    },
    steps: 'wait 1500',
  },
  'pearl-diver': { steps: 'hold 150 330 170 520; wait 2100' },
  'penalty-kick': { steps: 'tap 100 160; wait 380' },
  'picture-grid': {
    query: 'level=4',
    run(s) {
      s.answer.forEach((v: number, i: number) => i < 68 && (s.marks[i] = v ? 1 : 2))
    },
    steps: 'wait 200',
  },
  'pocket-squad': {
    run(s) {
      s.line = [{ kind: 'bear', hit: 6, hp: 9, copies: 3 }, { kind: 'turtle', hit: 3, hp: 8, copies: 2 }, { kind: 'fox', hit: 5, hp: 4, copies: 1 }, { kind: 'owl', hit: 3, hp: 5, copies: 3 }, { kind: 'duck', hit: 2, hp: 3, copies: 1 }]
      s.shop = [{ kind: 'frog', hit: 2, hp: 3, copies: 1 }, { kind: 'bear', hit: 2, hp: 5, copies: 1 }, { kind: 'bee', hit: 2, hp: 1, copies: 1 }]
      s.round = 6
      s.won = 4
      s.coins = 7
    },
    steps: 'tap 180 410; wait 250',
  },
  'quiet-cats': {
    query: 'option=1',
    run(s, game) {
      game.tap(180, 300)
      s.cat.forEach((cat: boolean, i: number) => {
        if (i % s.cols > s.cols * 0.72 && i > s.cols * 3) return
        if (cat) s.flag[i] = true
        else s.open[i] = true
      })
    },
    steps: 'wait 500',
  },
  'royal-ur': {
    run({ s }) {
      s.at[0].splice(0, 7, 15, 15, 12, 8, 4, 2, 0)
      s.at[1].splice(0, 7, 15, 10, 7, 13, 3, 0, 0)
    },
    steps: 'wait 200',
  },
  'signal-box': { query: 'level=9', steps: 'wait 4300' },
  'six-guesses': {
    run(s) {
      const words = s.answer === 'x' ? [] : document.documentElement.lang === 'vi' ? ['CAPHE', 'CONMA', 'BANHO'] : ['CRANE', 'STOLE', 'PLANT']
      s.guesses.push(...words)
    },
    steps: 'wait 200',
  },
  'sky-hopper': {
    run(s, game) {
      game.down(180, 300, 0)
      setInterval(() => {
        const next = s.gates.find((g: any) => g.x > 60)
        if (next && s.y > next.y + next.gap * 0.24) game.down(180, 300, 0)
      }, 16)
    },
    steps: 'wait 5400',
  },
  'sowing-stones': { steps: 'tap 116 400; wait 3600' },
  'stack-tower': {
    run(s) {
      const shifts = [0, 4, -3, 6, 2, -5, 3, 8, 1, 5, -2]
      let [x, w] = [95, 170]
      s.floors = shifts.map((d) => {
        w -= Math.abs(d)
        x += Math.max(0, d)
        return { x, w }
      })
      s.score = 10
      s.w = w
      s.x = x + 26
    },
    steps: 'wait 900',
  },
  'star-keeper': {
    run(s) {
      Object.assign(s, { time: 66, safe: 999, max: 8, hp: 7, level: 6 })
      const kinds = ['blob', 'bat', 'stone']
      s.foes = Array.from({ length: 22 }, (_, i) => ({ kind: kinds[i % 3], x: s.x + Math.cos(i * 2.4) * (150 + i * 9), y: s.y + Math.sin(i * 2.4) * (150 + i * 11), hp: 6, hit: 0, rest: 0, pulse: 0 }))
      Object.assign(s.powers, { spark: 3, haste: 2, orbit: 2, pulse: 1 })
    },
    steps: 'wait 1100',
  },
  'star-rooms': {
    query: 'level=16',
    run(s) {
      const n = s.n
      for (let y = 0; y < Math.ceil(n * 0.6); y++) {
        const x = s.answer[y]
        for (let i = 0; i < n; i++) {
          if (!s.marks[y * n + i]) s.marks[y * n + i] = 1
          if (!s.marks[i * n + x]) s.marks[i * n + x] = 1
        }
        s.marks[y * n + x] = 2
      }
    },
    steps: 'wait 200',
  },
  'tile-trio': { query: 'level=12' },
  'word-wheel': {
    run: (s) => void s.found.splice(0, s.found.length, ...s.found.map((_: boolean, i: number) => i < 3 || i === 4)),
    steps: 'wait 200',
  },
  'yacht-dice': {
    query: 'option=1',
    run(s) {
      s.sheets[0].scores = { ones: 3, threes: 9, fives: 20, house: 25, small: 30, chance: 21 }
      s.sheets[1].scores = { twos: 6, fours: 12, sixes: 18, three: 24, large: 40, yacht: 0 }
      s.dice = [6, 6, 2, 6, 6]
      s.held = [true, true, false, true, true]
      s.left = 1
    },
    steps: 'tap 90 248; wait 250',
  },
}
