/** The state of each stop, proof of delivery, cash on delivery, and re-planning what is left. Pure functions. */
import { distance, plan, type Point, routeLength } from './route.ts'
import type { Stop } from './stops.ts'

export type Reason = 'no-answer' | 'wrong-address' | 'refused' | 'rescheduled'
export const REASONS: Reason[] = ['no-answer', 'wrong-address', 'refused', 'rescheduled']

export type Stroke = [number, number][]

export type Outcome =
  | { status: 'delivered'; at: string; receivedBy: string; signature: Stroke[]; codCollected: number }
  | { status: 'failed'; at: string; reason: Reason; note: string }

/** Total length of the strokes, in the pad's points. A tap or a short scratch is not a signature. */
export function ink(strokes: Stroke[]): number {
  let total = 0
  for (const stroke of strokes) for (let i = 1; i < stroke.length; i++) total += Math.hypot(stroke[i][0] - stroke[i - 1][0], stroke[i][1] - stroke[i - 1][1])
  return total
}

export const MIN_INK = 60

/** The strokes as one SVG path. */
export function signaturePath(strokes: Stroke[]): string {
  return strokes
    .filter((s) => s.length)
    .map((s) => `M${s[0][0]} ${s[0][1]}` + (s.length === 1 ? 'l0.1 0' : s.slice(1).map(([x, y]) => `L${x} ${y}`).join('')))
    .join('')
}

export type ProofProblem = 'name' | 'signature' | 'cash'

export function proofProblems(stop: Stop, proof: { receivedBy: string; signature: Stroke[]; cashConfirmed: boolean }): ProofProblem[] {
  const problems: ProofProblem[] = []
  if (proof.receivedBy.trim().length < 2) problems.push('name')
  if (ink(proof.signature) < MIN_INK) problems.push('signature')
  if (stop.cod > 0 && !proof.cashConfirmed) problems.push('cash')
  return problems
}

export function cash(stops: Stop[], outcomes: Record<string, Outcome>) {
  let expected = 0
  let collected = 0
  let returned = 0
  for (const stop of stops) {
    expected += stop.cod
    const outcome = outcomes[stop.id]
    if (outcome?.status === 'delivered') collected += outcome.codCollected
    if (outcome?.status === 'failed') returned += stop.cod
  }
  return { expected, collected, returned, outstanding: expected - collected - returned }
}

export const pending = (order: string[], outcomes: Record<string, Outcome>) => order.filter((id) => !outcomes[id])

/** Where the driver is: the last stop with an outcome, or the depot. */
export function position(stops: Stop[], outcomes: Record<string, Outcome>, depot: Point): Point {
  const done = stops.filter((s) => outcomes[s.id]).sort((a, b) => Date.parse(outcomes[a.id].at) - Date.parse(outcomes[b.id].at))
  return done.at(-1) ?? depot
}

/** A fresh order for the stops still to do, from where the driver is now, ending at the depot. */
export function replan(stops: Stop[], outcomes: Record<string, Outcome>, depot: Point): string[] {
  const done = stops.filter((s) => outcomes[s.id]).sort((a, b) => Date.parse(outcomes[a.id].at) - Date.parse(outcomes[b.id].at))
  const left = stops.map((s, i) => [s, i] as const).filter(([s]) => !outcomes[s.id])
  const from = position(stops, outcomes, depot)
  const order = plan(from, depot, stops, left.map(([, i]) => i))
  return [...done.map((s) => s.id), ...order.map((i) => stops[i].id)]
}

/** Length of the whole day in this order, from the depot and back. */
export function dayLength(stops: Stop[], order: string[], depot: Point): number {
  return routeLength(depot, depot, stops, order.map((id) => stops.findIndex((s) => s.id === id)))
}

/** Distance still to drive: from the driver's position through the pending stops and back to the depot. */
export function remaining(stops: Stop[], order: string[], outcomes: Record<string, Outcome>, depot: Point): number {
  const from = position(stops, outcomes, depot)
  const ids = pending(order, outcomes)
  return ids.length ? routeLength(from, depot, stops, ids.map((id) => stops.findIndex((s) => s.id === id))) : distance(from, depot)
}
