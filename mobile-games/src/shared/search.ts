import type { Rng } from '../engine/rng.ts'

/** The rules of a board game for two. Side 0 likes a high value, side 1 a low one. */
export interface Rules<S, M> {
  /** Best first, if it can be guessed: that lets the search skip more. */
  moves(s: S): M[]
  /** Returns a new state; the old one stays as it is. */
  play(s: S, move: M): S
  turn(s: S): 0 | 1
  /** 0 or 1 has won, 2 is a draw, null means it goes on. */
  winner(s: S): 0 | 1 | 2 | null
  value(s: S): number
}

const WIN = 1e6

/**
 * Picks a move with alpha-beta search, one move deeper each time until `budget` positions have been looked at.
 * The limit counts positions, not milliseconds, so the same position gives the same move on every phone.
 */
export function think<S, M>(rules: Rules<S, M>, s: S, budget: number, rng: Rng, deepest = 12): M {
  let seen = 0
  const search = (at: S, depth: number, alpha: number, beta: number): number => {
    seen++
    const w = rules.winner(at)
    // A win that comes sooner is worth more, and a loss that comes later costs less.
    if (w !== null) return w === 2 ? 0 : (w ? -1 : 1) * (WIN + depth)
    if (!depth || seen > budget) return rules.value(at)
    const high = rules.turn(at) === 0
    let best = high ? -Infinity : Infinity
    for (const move of rules.moves(at)) {
      const v = search(rules.play(at, move), depth - 1, alpha, beta)
      if (high) alpha = Math.max(alpha, (best = Math.max(best, v)))
      else beta = Math.min(beta, (best = Math.min(best, v)))
      if (alpha >= beta) break
    }
    return best
  }
  const sign = rules.turn(s) === 0 ? 1 : -1
  let line = rng.shuffle([...rules.moves(s)]).map((move) => ({ move, v: 0 }))
  for (let depth = 1; depth <= deepest && line.length > 1; depth++) {
    let alpha = -Infinity
    const next: typeof line = []
    for (const { move } of line) {
      const at = rules.play(s, move)
      const v = sign * (sign > 0 ? search(at, depth - 1, alpha, Infinity) : search(at, depth - 1, -Infinity, -alpha))
      if (seen > budget) break
      next.push({ move, v })
      alpha = Math.max(alpha, v)
    }
    // An unfinished round only counts if its first moves, the best so far, were looked at.
    if (next.length) {
      const done = new Set(next.map((n) => n.move))
      const best = next.reduce((a, b) => (b.v > a.v ? b : a))
      line = [best, ...next.filter((n) => n !== best).sort((a, b) => b.v - a.v), ...line.filter((n) => !done.has(n.move))]
    }
    if (seen > budget || Math.abs(line[0]!.v) >= WIN) break
  }
  return line[0]!.move
}
