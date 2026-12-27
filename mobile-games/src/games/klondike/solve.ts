import { isRed, rankOf, suitOf } from '../../shared/cards.ts'
import type { State } from './rules.ts'

export interface Step {
  card: number
  to: number | 'home'
}
interface Node {
  cols: number[][]
  hidden: number[]
  home: number[]
  /** Stock and waste together: drawing one at a time, with no limit on going round, reaches any of these at any time. */
  talon: number[]
}

const fits = (col: number[], card: number): boolean => {
  const top = col.at(-1)
  return top === undefined ? rankOf(card) === 12 : rankOf(top) === rankOf(card) + 1 && isRed(top) !== isRed(card)
}

function apply(n: Node, { card, to }: Step): Node {
  const cols = n.cols.map((c) => c)
  const hidden = [...n.hidden]
  const home = [...n.home]
  let talon = n.talon
  let run = [card]
  if (talon.includes(card)) talon = talon.filter((c) => c !== card)
  else {
    const from = cols.findIndex((c) => c.includes(card))
    const at = cols[from]!.indexOf(card)
    run = cols[from]!.slice(at)
    cols[from] = cols[from]!.slice(0, at)
    hidden[from] = Math.max(0, Math.min(hidden[from]!, at - 1))
  }
  if (to === 'home') home[suitOf(card)]!++
  else cols[to] = [...cols[to]!, ...run]
  return { cols, hidden, home, talon }
}

/** Moves worth trying, the most promising first. */
function steps(n: Node): Step[] {
  const canHome = (card: number) => n.home[suitOf(card)] === rankOf(card)
  // A card nobody will need on the table any more goes home at once.
  const sure = (card: number) => canHome(card) && [0, 1, 2, 3].every((s) => s === suitOf(card) || n.home[s]! >= rankOf(card) - ((s % 2 === 1) === isRed(card) ? 2 : 1))
  const tops = n.cols.flatMap((c) => (c.length ? [c.at(-1)!] : []))
  for (const card of [...tops, ...n.talon]) if (sure(card)) return [{ card, to: 'home' }]

  const out: { step: Step; rank: number }[] = []
  const empty = n.cols.findIndex((c) => !c.length)
  n.cols.forEach((col, from) => {
    if (!col.length) return
    const top = col.at(-1)!
    if (canHome(top)) out.push({ step: { card: top, to: 'home' }, rank: n.hidden[from]! && col.length - 1 === n.hidden[from] ? 9 : 5 })
    for (let at = n.hidden[from]!; at < col.length; at++) {
      const card = col[at]!
      const whole = at === n.hidden[from]
      // Part of a run moves only to free the card under it for home.
      if (!whole && !canHome(col[at - 1]!)) continue
      n.cols.forEach((other, to) => {
        if (to === from || !fits(other, card) || (!other.length && (to !== empty || at === 0))) return
        out.push({ step: { card, to }, rank: whole ? (n.hidden[from] ? 8 + n.hidden[from]! / 10 : 4) : 3 })
      })
    }
  })
  for (const card of n.talon) {
    if (canHome(card)) out.push({ step: { card, to: 'home' }, rank: 6 })
    n.cols.forEach((other, to) => {
      if (fits(other, card) && (other.length || to === empty)) out.push({ step: { card, to }, rank: rankOf(card) === 12 ? 4.5 : 2 + rankOf(card) / 20 })
    })
  }
  return out.sort((a, b) => b.rank - a.rank).map(({ step }) => step)
}

/** Looks for a way to win from here, trying at most `budget` positions. Null means none was found, not that none exists. */
export function solve(s: Pick<State, 'stock' | 'waste' | 'home' | 'cols' | 'hidden'>, budget: number): Step[] | null {
  const seen = new Set<string>()
  const way: Step[] = []
  const go = (n: Node): boolean => {
    if (n.home.reduce((a, b) => a + b, 0) === 52) return true
    if (seen.size >= budget || way.length > 220) return false
    const key = `${n.home}|${n.cols.map((c, i) => `${n.hidden[i]}:${c}`).sort().join(';')}`
    if (seen.has(key)) return false
    seen.add(key)
    for (const step of steps(n)) {
      way.push(step)
      if (go(apply(n, step))) return true
      way.pop()
    }
    return false
  }
  return go({ cols: s.cols, hidden: s.hidden, home: s.home, talon: [...s.stock, ...s.waste] }) ? way : null
}
