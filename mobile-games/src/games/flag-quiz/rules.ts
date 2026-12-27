import type { Rng } from '../../engine/rng.ts'
import { FLAGS, type Flag } from './flags.ts'

export interface Ask {
  flag: Flag
  /** Shows the name and asks for the flag. */
  back: boolean
  choices: Flag[]
  answer: number
}

/** The n-th question. The flag that looks most like the right one is always among the answers. */
export function ask(n: number, rng: Rng, seen: Set<Flag>): Ask {
  const pool = FLAGS.slice(0, Math.min(FLAGS.length, 12 + n * 3)).filter((f) => !seen.has(f))
  if (!pool.length) seen.clear()
  const flag = rng.pick(pool.length ? pool : FLAGS)
  seen.add(flag)
  const twin = FLAGS.find((f) => f.en === flag.like)
  const others = rng.shuffle(FLAGS.filter((f) => f !== flag && f !== twin))
  const choices = rng.shuffle([flag, ...(twin ? [twin] : []), ...others].slice(0, 4))
  return { flag, back: n % 3 === 2, choices, answer: choices.indexOf(flag) }
}
