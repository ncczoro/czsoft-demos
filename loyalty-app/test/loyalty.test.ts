import assert from 'node:assert/strict'
import { createHash, createHmac } from 'node:crypto'
import { test } from 'node:test'
import { day, MEMBER, money, REWARDS } from '../src/catalog.ts'
import { balance, earn, type Entry, expiringSoon, nextTier, pointsFor, redeem, replay, spendLastYear, TIERS, tierFor } from '../src/points.ts'
import { seed } from '../src/seed.ts'
import { hex, hmacSha256, sha256, utf8 } from '../src/sha256.ts'
import { load, save, type State } from '../src/store.ts'
import { STRINGS } from '../src/strings.ts'
import { codeFor, secondsLeft, STEP_MS, verify } from '../src/token.ts'

const DAY = 86_400_000
const NOW = Date.parse('2026-12-23T03:41:00Z')
const iso = (t: number) => new Date(t).toISOString()
const [bronze, silver, gold] = TIERS

test('SHA-256 and HMAC match Node crypto, for block edges, Vietnamese text and long keys', () => {
  const inputs = ['', 'abc', 'a'.repeat(55), 'a'.repeat(56), 'a'.repeat(64), 'Cà phê sữa đá 🧋', 'x'.repeat(1000)]
  for (const text of inputs) {
    assert.equal(hex(sha256(utf8(text))), createHash('sha256').update(text).digest('hex'), `sha256 of ${text.length} chars`)
    for (const key of ['k', 'khoá bí mật', 'K'.repeat(64), 'K'.repeat(200)]) {
      assert.equal(hex(hmacSha256(utf8(key), utf8(text))), createHmac('sha256', key).update(text).digest('hex'))
    }
  }
  assert.deepEqual([...utf8('ệ🧋')], [...Buffer.from('ệ🧋')])
})

test('a card code is accepted within about a minute, once, and only unaltered', () => {
  const secretFor = (id: string) => (id === MEMBER.id ? MEMBER.secret : undefined)
  const used = new Set<string>()
  const code = codeFor(MEMBER.secret, MEMBER.id, NOW)
  assert.match(code, /^CZK1\.K000123\.\d+\.[0-9a-f]{20}$/)
  assert.deepEqual(verify(code, secretFor, NOW + STEP_MS, used), { ok: true, memberId: MEMBER.id, step: Math.floor(NOW / STEP_MS) })
  assert.deepEqual(verify(code, secretFor, NOW + STEP_MS, used), { ok: false, why: 'used' })
  // A screenshot taken two minutes earlier.
  assert.deepEqual(verify(codeFor(MEMBER.secret, MEMBER.id, NOW - 4 * STEP_MS), secretFor, NOW, new Set()), { ok: false, why: 'expired' })
  // Changing the member number breaks the signature; an unknown member or junk is refused before that.
  assert.deepEqual(verify(code.replace('K000123', 'K000124'), (id) => (id === 'K000124' ? 'other' : undefined), NOW, new Set()), { ok: false, why: 'bad-signature' })
  assert.deepEqual(verify(code.replace('K000123', 'K999999'), secretFor, NOW, new Set()), { ok: false, why: 'unknown-member' })
  assert.deepEqual(verify('https://example.com', secretFor, NOW, new Set()), { ok: false, why: 'format' })
  assert.equal(secondsLeft(Math.floor(NOW / STEP_MS) * STEP_MS + 12_000), 18)
})

test('points: whole points at the tier rate, rounded down', () => {
  assert.equal(pointsFor(85_000, bronze), 8)
  assert.equal(pointsFor(85_000, silver), 10)
  assert.equal(pointsFor(85_000, gold), 12)
  assert.equal(pointsFor(9_999, gold), 1)
  assert.equal(pointsFor(5_000, bronze), 0)
  assert.throws(() => earn([], { id: 'x', at: iso(NOW), amount: 10.5, store: 'S' }))
})

test('the tier comes from the last 12 months of spending, and applies from the next purchase', () => {
  let ledger: Entry[] = []
  ledger = earn(ledger, { id: 'a', at: iso(NOW - 400 * DAY), amount: 3_000_000, store: 'S' })
  assert.equal(tierFor(ledger, NOW).id, 'bronze', 'spending over a year ago does not count')
  ledger = earn(ledger, { id: 'b', at: iso(NOW - 10 * DAY), amount: 1_990_000, store: 'S' })
  assert.equal(tierFor(ledger, NOW).id, 'bronze')
  assert.deepEqual(nextTier(ledger, NOW), { tier: silver, need: 10_000 })
  ledger = earn(ledger, { id: 'c', at: iso(NOW - 5 * DAY), amount: 100_000, store: 'S' })
  assert.equal((ledger.at(-1) as Extract<Entry, { kind: 'earn' }>).points, 10, 'the purchase that crosses the line earns at the old rate')
  assert.equal(tierFor(ledger, NOW).id, 'silver')
  ledger = earn(ledger, { id: 'd', at: iso(NOW - DAY), amount: 100_000, store: 'S' })
  assert.equal((ledger.at(-1) as Extract<Entry, { kind: 'earn' }>).points, 12)
  assert.equal(spendLastYear(ledger, NOW), 2_190_000)
})

test('redeeming spends the oldest points first, and points expire after 12 months', () => {
  let ledger: Entry[] = []
  ledger = earn(ledger, { id: 'old', at: iso(NOW - 360 * DAY), amount: 500_000, store: 'S' }) // 50 points, expire in 5 days
  ledger = earn(ledger, { id: 'new', at: iso(NOW - 100 * DAY), amount: 300_000, store: 'S' }) // 30 points
  assert.equal(balance(ledger, NOW), 80)
  assert.deepEqual(expiringSoon(ledger, NOW), { points: 50, first: NOW - 360 * DAY + 365 * DAY })

  const spent = redeem(ledger, { id: 'iced-milk-coffee', cost: 60 }, iso(NOW), 'r1', 'K-1')
  assert.ok(spent.ok)
  assert.equal(balance(spent.ledger, NOW), 20)
  assert.deepEqual(expiringSoon(spent.ledger, NOW).points, 0, 'the 50 expiring points were used first')
  assert.deepEqual(replay(spent.ledger, NOW).lots, [{ entryId: 'new', left: 20, expiresAt: NOW - 100 * DAY + 365 * DAY }])

  assert.deepEqual(redeem(spent.ledger, { id: 'peach-tea', cost: 80 }, iso(NOW), 'r2', 'K-2'), { ok: false, why: 'not-enough', short: 60 })

  // Without the redemption, the old points lapse after day 365.
  const later = NOW + 6 * DAY
  assert.equal(balance(ledger, later), 30)
  const expiry = replay(ledger, later).events.find((e) => e.kind === 'expire')
  assert.deepEqual(expiry, { id: 'x-old', kind: 'expire', at: iso(NOW + 5 * DAY), points: 50 })
  assert.equal(redeem(ledger, { id: 'iced-milk-coffee', cost: 60 }, iso(later), 'r3', 'K-3').ok, false)
})

test('the sample history has a tier, points about to expire and points that already did', () => {
  const { ledger } = seed(NOW)
  assert.equal(tierFor(ledger, NOW).id, 'silver')
  assert.equal(balance(ledger, NOW), 493)
  assert.ok(expiringSoon(ledger, NOW).points > 0)
  assert.ok(replay(ledger, NOW).events.some((e) => e.kind === 'expire'))
  assert.ok(ledger.every((e) => Date.parse(e.at) < NOW))
})

test('the state survives a restart; unreadable data counts as a first launch', async () => {
  const map = new Map<string, string>()
  const storage = { getItem: async (k: string) => map.get(k) ?? null, setItem: async (k: string, v: string) => void map.set(k, v) }
  assert.equal(await load(storage), null)
  const state: State = { ...seed(NOW, 'en'), usedCodes: ['K000123.1'] }
  await save(storage, state)
  assert.deepEqual(await load(storage), state)
  map.set('loyalty-app/state', '{not json')
  assert.equal(await load(storage), null)
})

test('text in both languages, money and dates in Vietnam time', () => {
  assert.deepEqual(Object.keys(STRINGS.vi).sort(), Object.keys(STRINGS.en).sort())
  for (const r of REWARDS) assert.ok(r.name.vi && r.name.en)
  assert.equal(money(1_250_000, 'vi'), '1.250.000 ₫')
  assert.equal(money(1_250_000, 'en'), '1,250,000 ₫')
  assert.equal(day('2026-12-31T18:30:00Z'), '01/01/2027')
})
