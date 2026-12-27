import { Rng } from '../engine/rng.ts'
import { think, type Rules } from './search.ts'

/** For tests: plays whole games between two budgets, changing sides each time. Returns points of the first, from 0 to 1. */
export function match<S, M>(rules: Rules<S, M>, start: (rng: Rng) => S, strong: number, weak: number, games: number, slip = 0.2): { points: number; plies: number; slowest: number } {
  let points = 0
  let plies = 0
  let slowest = 0
  for (let g = 0; g < games; g++) {
    const rng = new Rng(g + 1)
    const side = (g % 2) as 0 | 1
    let s = start(rng)
    let w = rules.winner(s)
    for (let n = 0; w === null; n++) {
      if (n > 600) throw new Error('a game without an end')
      const mine = rules.turn(s) === side
      const from = performance.now()
      const move = !mine && rng.chance(slip) ? rng.pick(rules.moves(s)) : think(rules, s, mine ? strong : weak, rng)
      if (mine) slowest = Math.max(slowest, performance.now() - from)
      s = rules.play(s, move)
      w = rules.winner(s)
      plies++
    }
    points += w === 2 ? 0.5 : w === side ? 1 : 0
  }
  return { points: points / games, plies: plies / games, slowest }
}
