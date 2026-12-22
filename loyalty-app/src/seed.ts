/**
 * The first-launch history: 14 months of visits, so the card shows a tier, points about to expire and points
 * that already have. Built with the same earn() and redeem() as the app, so the tiers are applied as they
 * would have been at the time.
 */
import { type Lang, REWARDS, STORES } from './catalog.ts'
import { earn, type Entry, redeem } from './points.ts'
import { fresh, type State } from './store.ts'

const DAY = 86_400_000
const AMOUNTS = [55_000, 89_000, 120_000, 65_000, 145_000, 78_000, 210_000, 99_000]

export function seed(now: number, lang: Lang = 'vi'): State {
  let ledger: Entry[] = []
  // A visit every 9 days, at 08:15 Vietnam time, from 430 days ago until about a week ago.
  const morning = (t: number) => Math.floor((t + 7 * 3_600_000) / DAY) * DAY + (1 * 60 + 15) * 60_000
  let visit = 0
  for (let ago = 430; ago >= 2; ago -= 9, visit++) {
    const at = new Date(morning(now - ago * DAY)).toISOString()
    ledger = earn(ledger, { id: `s${visit}`, at, amount: AMOUNTS[visit % AMOUNTS.length], store: STORES[visit % STORES.length] })
    // One coffee redeemed half a year ago. Redemptions spend the oldest points first, so a later one would use up
    // the points that are about to expire, which the demo wants to show.
    if (ago === 196) {
      const later = new Date(Date.parse(at) + 3_600_000).toISOString()
      const result = redeem(ledger, REWARDS.find((r) => r.id === 'iced-milk-coffee')!, later, `r${visit}`, 'K-7Q2M4D')
      if (result.ok) ledger = result.ledger
    }
  }
  return { ...fresh(lang), ledger }
}
