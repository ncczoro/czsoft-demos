/**
 * Points: earned per purchase at the member's tier rate, kept for 12 months, and spent oldest first. The ledger
 * is a list of purchases and redemptions; balances, expiry and tiers are worked out from it, so nothing can drift
 * out of step.
 */

export type TierId = 'bronze' | 'silver' | 'gold'

export interface Tier {
  id: TierId
  /** Spend in the last 12 months, in đồng, needed to reach this tier. */
  min: number
  /** Points per 10,000 ₫, in hundredths: 125 means 1.25. */
  rate: number
}

export const TIERS: Tier[] = [
  { id: 'bronze', min: 0, rate: 100 },
  { id: 'silver', min: 2_000_000, rate: 125 },
  { id: 'gold', min: 5_000_000, rate: 150 },
]

/** Đồng spent per point at the base rate. */
export const SPEND_PER_POINT = 10_000
export const LIFETIME_DAYS = 365
const DAY = 86_400_000

export type Entry =
  | { id: string; kind: 'earn'; at: string; amount: number; points: number; tier: TierId; store: string }
  | { id: string; kind: 'redeem'; at: string; points: number; rewardId: string; code: string }

export interface Lot {
  entryId: string
  left: number
  expiresAt: number
}

/** What happened to the points, including expiries, oldest first. */
export type Event = Entry | { id: string; kind: 'expire'; at: string; points: number }

export const expiresAt = (earnedAt: string) => Date.parse(earnedAt) + LIFETIME_DAYS * DAY

/** Replays the ledger up to `now`: the lots still holding points, and every event including expiries. */
export function replay(ledger: Entry[], now: number): { lots: Lot[]; events: Event[] } {
  const sorted = [...ledger].sort((a, b) => Date.parse(a.at) - Date.parse(b.at))
  let lots: Lot[] = []
  const events: Event[] = []
  const expireUntil = (t: number) => {
    for (const lot of lots) if (lot.expiresAt <= t && lot.left > 0) events.push({ id: `x-${lot.entryId}`, kind: 'expire', at: new Date(lot.expiresAt).toISOString(), points: lot.left })
    lots = lots.filter((lot) => lot.expiresAt > t && lot.left > 0)
  }
  for (const entry of sorted) {
    const t = Date.parse(entry.at)
    if (t > now) break
    expireUntil(t)
    if (entry.kind === 'earn') lots.push({ entryId: entry.id, left: entry.points, expiresAt: expiresAt(entry.at) })
    else {
      let owed = entry.points
      for (const lot of lots) {
        const take = Math.min(lot.left, owed)
        lot.left -= take
        owed -= take
      }
      if (owed > 0) throw new Error(`redemption ${entry.id} spends ${owed} points more than the balance`)
      lots = lots.filter((lot) => lot.left > 0)
    }
    events.push(entry)
  }
  expireUntil(now)
  events.sort((a, b) => Date.parse(a.at) - Date.parse(b.at))
  return { lots, events }
}

export const balance = (ledger: Entry[], now: number) => replay(ledger, now).lots.reduce((sum, lot) => sum + lot.left, 0)

/** Points that expire within `days`, and the first date they go. */
export function expiringSoon(ledger: Entry[], now: number, days = 30): { points: number; first?: number } {
  const soon = replay(ledger, now).lots.filter((lot) => lot.expiresAt <= now + days * DAY)
  return { points: soon.reduce((sum, lot) => sum + lot.left, 0), first: soon[0]?.expiresAt }
}

export function spendLastYear(ledger: Entry[], now: number): number {
  return ledger.filter((e) => e.kind === 'earn' && Date.parse(e.at) <= now && Date.parse(e.at) > now - LIFETIME_DAYS * DAY).reduce((sum, e) => sum + (e.kind === 'earn' ? e.amount : 0), 0)
}

export function tierFor(ledger: Entry[], now: number): Tier {
  const spend = spendLastYear(ledger, now)
  return [...TIERS].reverse().find((t) => spend >= t.min)!
}

/** The next tier and the spend still needed, or nothing at the top. */
export function nextTier(ledger: Entry[], now: number): { tier: Tier; need: number } | undefined {
  const spend = spendLastYear(ledger, now)
  const next = TIERS.find((t) => t.min > spend)
  return next && { tier: next, need: next.min - spend }
}

/** Whole points only, rounded down: 85,000 ₫ at 1.25 is 10 points, not 10.6. */
export const pointsFor = (amount: number, tier: Tier) => Math.floor((amount * tier.rate) / (SPEND_PER_POINT * 100))

/** Records a purchase at the tier the member held before it. */
export function earn(ledger: Entry[], purchase: { id: string; at: string; amount: number; store: string }): Entry[] {
  if (!Number.isInteger(purchase.amount) || purchase.amount <= 0) throw new Error('amount must be a positive whole number of đồng')
  const tier = tierFor(ledger, Date.parse(purchase.at) - 1)
  return [...ledger, { ...purchase, kind: 'earn', points: pointsFor(purchase.amount, tier), tier: tier.id }]
}

export type Redeemed = { ok: true; ledger: Entry[]; entry: Entry } | { ok: false; why: 'not-enough'; short: number }

export function redeem(ledger: Entry[], reward: { id: string; cost: number }, at: string, id: string, code: string): Redeemed {
  const have = balance(ledger, Date.parse(at))
  if (have < reward.cost) return { ok: false, why: 'not-enough', short: reward.cost - have }
  const entry: Entry = { id, kind: 'redeem', at, points: reward.cost, rewardId: reward.id, code }
  return { ok: true, ledger: [...ledger, entry], entry }
}
