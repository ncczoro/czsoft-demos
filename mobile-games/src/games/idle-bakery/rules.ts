/** Each helper costs 15% more than the one before. This is the usual shape of the genre: buying is always exciting, never final. */
export const GROWTH = 1.15
export const HELPERS = ['oven', 'baker', 'stall', 'bike', 'shop', 'train'] as const
export type Helper = (typeof HELPERS)[number]
export const BASE: Record<Helper, { cost: number; makes: number }> = {
  oven: { cost: 15, makes: 0.3 },
  baker: { cost: 120, makes: 2 },
  stall: { cost: 1300, makes: 12 },
  bike: { cost: 14_000, makes: 70 },
  shop: { cost: 160_000, makes: 420 },
  train: { cost: 2_000_000, makes: 2600 },
}
/** Owning this many doubles what they all make. */
export const STEPS = [10, 25, 50, 100, 150, 200]
/** The bakery works without you for this long at most. */
export const AWAY = 8 * 3600

export interface State {
  bread: number
  /** All bread of this bakery, which decides the stars. */
  total: number
  own: Record<Helper, number>
  stars: number
  taps: number
  /** When it was last saved, in milliseconds. */
  at: number
}
export const start = (at: number): State => ({ bread: 0, total: 0, own: { oven: 0, baker: 0, stall: 0, bike: 0, shop: 0, train: 0 }, stars: 0, taps: 0, at })

export const bonus = (s: State): number => 1 + s.stars * 0.1
export const doubled = (n: number): number => 2 ** STEPS.filter((step) => n >= step).length
export const makes = (s: State, h: Helper): number => BASE[h].makes * s.own[h] * doubled(s.own[h]) * bonus(s)
export const rate = (s: State): number => HELPERS.reduce((sum, h) => sum + makes(s, h), 0)
/** A tap is worth one loaf, and later a small part of what the bakery makes in a second. */
export const perTap = (s: State): number => Math.max(1, Math.floor(bonus(s) + rate(s) * 0.05))
export const cost = (s: State, h: Helper, count = 1): number => Math.ceil((BASE[h].cost * GROWTH ** s.own[h] * (GROWTH ** count - 1)) / (GROWTH - 1))
export const nextStep = (n: number): number | null => STEPS.find((step) => step > n) ?? null

function gain(s: State, bread: number): void {
  s.bread += bread
  s.total += bread
}
export function tap(s: State): number {
  const loaves = perTap(s)
  s.taps++
  gain(s, loaves)
  return loaves
}
export const work = (s: State, seconds: number): void => gain(s, rate(s) * seconds)
export function buy(s: State, h: Helper, count = 1): boolean {
  const price = cost(s, h, count)
  if (s.bread < price) return false
  s.bread -= price
  s.own[h] += count
  return true
}

/** Bread made while the game was closed. */
export function comeBack(s: State, now: number): { seconds: number; bread: number } {
  const seconds = Math.max(0, Math.min(AWAY, (now - s.at) / 1000))
  const before = s.bread
  work(s, seconds)
  s.at = now
  return { seconds, bread: s.bread - before }
}

/** Stars a new bakery would start with on top of the old ones. */
export const newStars = (s: State): number => Math.floor(Math.sqrt(s.total / 250_000))
export function moveOn(s: State): boolean {
  const stars = newStars(s)
  if (stars < 1) return false
  Object.assign(s, { ...start(s.at), stars: s.stars + stars, taps: s.taps })
  return true
}

/** Reads what was saved, whatever it is. */
export function restore(saved: unknown, now: number): State {
  const s = start(now)
  if (!saved || typeof saved !== 'object') return s
  const from = saved as Partial<State>
  const number = (v: unknown, or: number) => (typeof v === 'number' && Number.isFinite(v) && v >= 0 ? v : or)
  s.bread = number(from.bread, 0)
  s.total = Math.max(s.bread, number(from.total, 0))
  s.stars = Math.floor(number(from.stars, 0))
  s.taps = Math.floor(number(from.taps, 0))
  // A clock that was set back must not take bread away.
  s.at = Math.min(now, number(from.at, now))
  for (const h of HELPERS) s.own[h] = Math.min(999, Math.floor(number(from.own?.[h], 0)))
  return s
}
