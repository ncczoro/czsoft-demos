/** The first-launch state: a planned day with three deliveries done and one failed, so every state shows. */
import type { Outcome, Stroke } from './delivery.ts'
import { plan } from './route.ts'
import type { State } from './store.ts'
import { DEPOT, type Lang, STOPS } from './stops.ts'

/** A made-up scribble on the 300 × 120 pad, different for each seed. */
export function scribble(seed: number): Stroke[] {
  const main: Stroke = []
  for (let i = 0; i <= 40; i++) {
    const t = i / 40
    main.push([Math.round(30 + t * 200), Math.round(70 - Math.sin(t * Math.PI * (3 + (seed % 3))) * (22 + seed * 3) - t * 12)])
  }
  const cross: Stroke = [
    [Math.round(60 + seed * 10), 96],
    [Math.round(240 - seed * 6), 88],
  ]
  return [main, cross]
}

export function seed(now: Date, lang: Lang = 'vi'): State {
  const order = plan(DEPOT, DEPOT, STOPS).map((i) => STOPS[i].id)
  // Minutes before now, so the finished stops are always in the past and in driving order.
  const ago = (minutes: number) => new Date(now.getTime() - minutes * 60_000).toISOString()
  const outcomes: Record<string, Outcome> = {}
  const times = [120, 97, 68]
  order.slice(0, 3).forEach((id, n) => {
    const stop = STOPS.find((s) => s.id === id)!
    outcomes[id] = { status: 'delivered', at: ago(times[n]), receivedBy: stop.recipient, signature: scribble(n), codCollected: stop.cod }
  })
  outcomes[order[3]] = {
    status: 'failed',
    at: ago(43),
    reason: 'no-answer',
    note: lang === 'vi' ? 'Gọi 3 lần không nghe máy' : 'Called 3 times, no answer',
  }
  const sent = Object.entries(outcomes).map(([id, o], n) => ({ id: `seed${n}`, jobId: id, sentAt: o.at }))
  return { version: 1, lang, order, outcomes, outbox: [], sent }
}
