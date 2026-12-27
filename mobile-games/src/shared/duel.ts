import type { Ctx, GameText } from '../engine/types.ts'
import { word } from '../engine/words.ts'
import { think, type Rules } from './search.ts'

export interface Duel<S, M> {
  readonly s: S
  /** May a person move now? */
  readonly open: boolean
  play(move: M): void
  /** The name of a side: "You" and "Computer", or the two colours when two people play. */
  name(side: 0 | 1): string
}

interface Style<S, M> {
  /** What the two sides are called when two people play. */
  names: readonly [string, string]
  /** Positions the computer may look at: easy, then hard. */
  budget: readonly [number, number]
  /** How often the easy computer moves without thinking. */
  slip?: number
  /** Called after each move. Returns the milliseconds its animation takes. */
  moved(move: M, before: S, after: S): number
  /** For the screen reader. */
  describe?(move: M, before: S): string
}

/** Runs a board game for two: whose turn it is, the computer's answers and the end. Options are easy, hard, two players. */
export function duel<S, M>(ctx: Ctx<GameText>, rules: Rules<S, M>, first: S, style: Style<S, M>): Duel<S, M> {
  const people = ctx.option === 2
  let s = first
  let busy = false
  const name = (side: 0 | 1) => (people ? style.names[side] : word(ctx.lang, side ? 'ai' : 'you'))

  const answer = () => {
    busy = false
    ctx.wake(80)
    if (people || rules.turn(s) === 0) return
    busy = true
    // A short pause, so the move can be followed.
    ctx.after(380, () => {
      const easy = ctx.option === 0
      const list = rules.moves(s)
      const move = easy && ctx.rng.chance(style.slip ?? 0.2) ? ctx.rng.pick(list) : think(rules, s, style.budget[easy ? 0 : 1], ctx.rng)
      go(move)
    })
  }
  const go = (move: M) => {
    const before = s
    s = rules.play(s, move)
    const said = style.describe?.(move, before)
    if (said) ctx.say(`${name(rules.turn(before))}: ${said}`)
    busy = true
    const ms = style.moved(move, before, s)
    const winner = rules.winner(s)
    if (winner === null) {
      if (ms) ctx.after(ms, answer)
      else answer()
      return
    }
    ctx.end({
      won: people || winner === 2 ? undefined : winner === 0,
      title: winner === 2 ? word(ctx.lang, 'drawn') : people ? `${style.names[winner]} ${word(ctx.lang, 'wins')}` : undefined,
      delay: ms + 900,
    })
  }
  ctx.after(1, answer)
  return {
    get s() {
      return s
    },
    get open() {
      return !busy && rules.winner(s) === null
    },
    play(move) {
      if (!busy && rules.winner(s) === null) go(move)
    },
    name,
  }
}
