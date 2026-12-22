import AsyncStorage from '@react-native-async-storage/async-storage'
import { StatusBar } from 'expo-status-bar'
import { useEffect, useMemo, useState } from 'react'
import { Platform, Pressable, ScrollView, StyleSheet, Text, TextInput, View } from 'react-native'
import { SafeAreaProvider, SafeAreaView } from 'react-native-safe-area-context'
import Svg, { Path, Rect } from 'react-native-svg'
import { encode } from 'uqr'
import { BRAND, day, type Lang, MEMBER, money, REWARDS, rewardById } from './src/catalog.ts'
import { balance, earn, type Entry, expiringSoon, nextTier, redeem, replay, spendLastYear, tierFor } from './src/points.ts'
import { seed } from './src/seed.ts'
import { load, save, type State } from './src/store.ts'
import { STRINGS, type Strings } from './src/strings.ts'
import { codeFor, secondsLeft, STEP_MS, stepAt, verify } from './src/token.ts'

type Tab = 'card' | 'rewards' | 'history' | 'counter'
const TABS: Tab[] = ['card', 'rewards', 'history', 'counter']

const C = {
  bg: '#f7f2ea',
  paper: '#ffffff',
  ink: '#2a1d15',
  muted: '#6b5a4c',
  line: '#e4d9ca',
  brand: '#6b3f22',
  card: '#2f2119',
  cream: '#f3e6d3',
  creamMuted: '#cdb9a0',
  good: '#166534',
  goodSoft: '#e3f2e6',
  bad: '#b91c1c',
  badSoft: '#fbeaea',
  warnSoft: '#fdf1dc',
  warn: '#8a4b0f',
}

/** The counter also knows a second member, so a code edited to their number fails on its signature. */
const DIRECTORY: Record<string, string> = { [MEMBER.id]: MEMBER.secret, K000124: 'demo-secret-K000124-do-not-reuse' }

const query = Platform.OS === 'web' && typeof location !== 'undefined' ? new URLSearchParams(location.search) : new URLSearchParams()

export default function App() {
  return (
    <SafeAreaProvider>
      <Main />
    </SafeAreaProvider>
  )
}

function Main() {
  const [state, setState] = useState<State | null>(null)
  const [tab, setTab] = useState<Tab>(() => (TABS as string[]).includes(query.get('tab') ?? '') ? (query.get('tab') as Tab) : 'card')
  const [now, setNow] = useState(Date.now())

  useEffect(() => {
    load(AsyncStorage).then((saved) => {
      const asked = query.get('lang')
      const lang: Lang = asked === 'en' || asked === 'vi' ? asked : (saved?.lang ?? 'vi')
      setState(saved ? { ...saved, lang } : seed(Date.now(), lang))
    })
    const timer = setInterval(() => setNow(Date.now()), 1000)
    return () => clearInterval(timer)
  }, [])

  useEffect(() => {
    if (state) save(AsyncStorage, state)
  }, [state])

  if (!state) return <View style={styles.screen} />
  const t = STRINGS[state.lang]
  const update = (fn: (s: State) => State) => setState((s) => (s ? fn(s) : s))

  return (
    <SafeAreaView style={styles.screen} edges={['top', 'left', 'right', 'bottom']}>
      <StatusBar style="dark" />
      <View style={styles.top}>
        <Text style={styles.brand}>{BRAND}</Text>
        <Pressable testID="lang" role="button" aria-label={t.languageName} onPress={() => update((s) => ({ ...s, lang: s.lang === 'vi' ? 'en' : 'vi' }))} style={styles.langButton}>
          <Text style={styles.langText}>{t.language}</Text>
        </Pressable>
      </View>
      <View style={styles.content}>
        {tab === 'card' && <Card state={state} t={t} now={now} />}
        {tab === 'rewards' && <Rewards state={state} t={t} update={update} />}
        {tab === 'history' && <History state={state} t={t} now={now} />}
        {tab === 'counter' && <Counter state={state} t={t} update={update} reset={() => setState(seed(Date.now(), state.lang))} />}
      </View>
      <View style={styles.tabs} role="tablist">
        {TABS.map((id) => (
          <Pressable key={id} testID={`tab-${id}`} role="tab" aria-selected={tab === id} onPress={() => setTab(id)} style={styles.tab}>
            <View style={[styles.tabMark, tab === id && { backgroundColor: C.brand }]} />
            <Text style={[styles.tabText, tab === id && { color: C.brand }]} numberOfLines={2}>
              {t.tabs[id]}
            </Text>
          </Pressable>
        ))}
      </View>
    </SafeAreaView>
  )
}

function Qr({ value, size, label }: { value: string; size: number; label: string }) {
  const path = useMemo(() => {
    const { data } = encode(value, { ecc: 'M', border: 0 })
    let d = ''
    data.forEach((row, y) => row.forEach((on, x) => (d += on ? `M${x} ${y}h1v1h-1z` : '')))
    return { d, n: data.length }
  }, [value])
  const pad = 2
  return (
    <View role="img" aria-label={label}>
      <Svg width={size} height={size} viewBox={`${-pad} ${-pad} ${path.n + pad * 2} ${path.n + pad * 2}`}>
        <Rect x={-pad} y={-pad} width={path.n + pad * 2} height={path.n + pad * 2} fill="#ffffff" />
        <Path d={path.d} fill="#000000" />
      </Svg>
    </View>
  )
}

function Card({ state, t, now }: { state: State; t: Strings; now: number }) {
  const step = stepAt(now)
  const code = useMemo(() => codeFor(MEMBER.secret, MEMBER.id, step * STEP_MS), [step])
  const tier = tierFor(state.ledger, now)
  const next = nextTier(state.ledger, now)
  const spend = spendLastYear(state.ledger, now)
  const soon = expiringSoon(state.ledger, now)
  const left = secondsLeft(now)
  const progress = next ? Math.min(1, spend / next.tier.min) : 1
  return (
    <ScrollView contentContainerStyle={styles.body}>
      <View style={styles.memberCard}>
        <View style={styles.row}>
          <View style={{ flex: 1 }}>
            <Text style={styles.cardSmall}>{t.member}</Text>
            <Text style={styles.cardName}>{MEMBER.name}</Text>
            <Text style={styles.cardSmall}>{MEMBER.id}</Text>
          </View>
          <View style={styles.tierChip}>
            <Text style={styles.tierText}>{t.tier[tier.id]}</Text>
          </View>
        </View>
        <Text testID="balance" style={styles.points}>
          {balance(state.ledger, now)} <Text style={styles.pointsUnit}>{t.pointsUnit}</Text>
        </Text>
        <View style={styles.qrBox}>
          <Qr value={code} size={196} label={t.codeHint} />
        </View>
        <View style={styles.timerTrack}>
          <View style={[styles.timerFill, { width: `${(left / (STEP_MS / 1000)) * 100}%` }]} />
        </View>
        <Text style={styles.cardSmall}>{t.codeChanges(left)}</Text>
        <Text style={[styles.cardSmall, { marginTop: 4 }]}>{t.codeHint}</Text>
      </View>

      {soon.points > 0 && soon.first && (
        <View style={[styles.notice, { backgroundColor: C.warnSoft }]}>
          <Text style={[styles.noticeText, { color: C.warn }]}>{t.expiring(soon.points, day(soon.first))}</Text>
        </View>
      )}

      <View style={styles.panel}>
        <Text style={styles.label}>
          {t.tier[tier.id]} · {t.rate(tier.rate)}
        </Text>
        <View style={styles.progressTrack}>
          <View style={[styles.progressFill, { width: `${progress * 100}%` }]} />
        </View>
        <Text style={styles.muted}>{t.spent(money(spend, state.lang))}</Text>
        <Text style={styles.muted}>{next ? t.toNext(money(next.need, state.lang), `${t.tier[next.tier.id]} (${t.rate(next.tier.rate)})`) : t.top}</Text>
        <Text style={[styles.small, { marginTop: 6 }]}>{t.earnRule}</Text>
      </View>
      <Text style={[styles.small, styles.center]}>{t.sample}</Text>
    </ScrollView>
  )
}

const voucherCode = () => 'K-' + Array.from({ length: 6 }, () => 'ABCDEFGHJKMNPQRSTUVWXYZ23456789'[Math.floor(Math.random() * 31)]).join('')

function Rewards({ state, t, update }: { state: State; t: Strings; update: (fn: (s: State) => State) => void }) {
  const [asking, setAsking] = useState<string | null>(null)
  const [done, setDone] = useState<{ name: string; code: string } | null>(null)
  const have = balance(state.ledger, Date.now())
  return (
    <ScrollView contentContainerStyle={styles.body}>
      <Text style={styles.h1}>{t.rewardsTitle}</Text>
      <Text style={styles.muted}>{t.have(have)}</Text>
      {done && (
        <View testID="redeemed" style={[styles.notice, { backgroundColor: C.goodSoft }]}>
          <Text style={[styles.noticeText, { color: C.good }]}>{t.redeemed(done.name, done.code)}</Text>
        </View>
      )}
      {REWARDS.map((reward) => {
        const short = reward.cost - have
        const name = reward.name[state.lang]
        return (
          <View key={reward.id} style={styles.panel}>
            <View style={styles.row}>
              <View style={{ flex: 1, paddingRight: 12 }}>
                <Text style={styles.label}>{name}</Text>
                <Text style={styles.muted}>{t.points(reward.cost)}</Text>
              </View>
              {asking !== reward.id && (
                <Pressable
                  testID={`redeem-${reward.id}`}
                  role="button"
                  aria-disabled={short > 0}
                  disabled={short > 0}
                  onPress={() => {
                    setDone(null)
                    setAsking(reward.id)
                  }}
                  style={[styles.smallButton, short > 0 && styles.disabled]}
                >
                  <Text style={styles.smallButtonText}>{t.redeem}</Text>
                </Pressable>
              )}
            </View>
            {short > 0 && <Text style={styles.small}>{t.short(short)}</Text>}
            {asking === reward.id && (
              <View style={[styles.row, { marginTop: 10, gap: 8, justifyContent: 'flex-end' }]}>
                <Text style={[styles.label, { flex: 1 }]}>{t.confirm(reward.cost)}</Text>
                <Pressable role="button" onPress={() => setAsking(null)} style={styles.ghostButton}>
                  <Text style={styles.ghostText}>{t.cancel}</Text>
                </Pressable>
                <Pressable
                  testID={`confirm-${reward.id}`}
                  role="button"
                  onPress={() => {
                    const code = voucherCode()
                    const result = redeem(state.ledger, reward, new Date().toISOString(), `r${Date.now()}`, code)
                    setAsking(null)
                    if (result.ok) {
                      update((s) => ({ ...s, ledger: result.ledger }))
                      setDone({ name, code })
                    }
                  }}
                  style={styles.smallButton}
                >
                  <Text style={styles.smallButtonText}>{t.yes}</Text>
                </Pressable>
              </View>
            )}
          </View>
        )
      })}
    </ScrollView>
  )
}

function History({ state, t, now }: { state: State; t: Strings; now: number }) {
  const events = useMemo(() => replay(state.ledger, now).events.reverse(), [state.ledger, now])
  return (
    <ScrollView contentContainerStyle={styles.body}>
      <Text style={styles.h1}>{t.historyTitle}</Text>
      <View style={styles.panel}>
        {events.map((e, i) => {
          const title = e.kind === 'earn' ? e.store : e.kind === 'redeem' ? t.reward(rewardById(e.rewardId)?.name[state.lang] ?? e.rewardId) : t.expired
          const detail = e.kind === 'earn' ? `${money(e.amount, state.lang)} · ${t.tier[e.tier]}` : e.kind === 'redeem' ? e.code : ''
          const sign = e.kind === 'earn' ? '+' : '−'
          return (
            <View key={e.id} style={[styles.historyRow, i > 0 && styles.rule]}>
              <View style={{ flex: 1, paddingRight: 8 }}>
                <Text style={[styles.label, e.kind === 'expire' && { color: C.muted }]}>{title}</Text>
                <Text style={styles.small}>
                  {day(e.at)}
                  {detail ? ` · ${detail}` : ''}
                </Text>
              </View>
              <Text style={[styles.delta, { color: e.kind === 'earn' ? C.good : e.kind === 'redeem' ? C.ink : C.muted }]}>
                {sign}
                {e.points}
              </Text>
            </View>
          )
        })}
      </View>
    </ScrollView>
  )
}

type Scan = 'now' | 'old' | 'again' | 'forged'

function Counter({ state, t, update, reset }: { state: State; t: Strings; update: (fn: (s: State) => State) => void; reset: () => void }) {
  const [amount, setAmount] = useState('85000')
  const [last, setLast] = useState<string | null>(null)
  const [result, setResult] = useState<{ ok: boolean; text: string; code: string } | null>(null)

  const scan = (kind: Scan) => {
    const now = Date.now()
    const value = Number(amount.replace(/\D/g, ''))
    if (!value) return setResult({ ok: false, text: t.amountInvalid, code: '' })
    const fresh = codeFor(MEMBER.secret, MEMBER.id, now)
    const code = kind === 'now' ? fresh : kind === 'old' ? codeFor(MEMBER.secret, MEMBER.id, now - 120_000) : kind === 'again' ? (last ?? fresh) : fresh.replace(MEMBER.id, 'K000124')
    const used = new Set(state.usedCodes)
    const verdict = verify(code, (id) => DIRECTORY[id], now, used)
    if (!verdict.ok) return setResult({ ok: false, text: t.why[verdict.why], code })
    if (verdict.memberId !== MEMBER.id) return setResult({ ok: false, text: t.why['unknown-member'], code })
    const before = tierFor(state.ledger, now)
    const ledger: Entry[] = earn(state.ledger, { id: `p${now}`, at: new Date(now).toISOString(), amount: value, store: `${BRAND} · ${t.tabs.counter}` })
    const added = ledger.at(-1)!.points
    const after = tierFor(ledger, now + 1)
    update((s) => ({ ...s, ledger, usedCodes: [...used].slice(-200) }))
    setLast(code)
    setResult({ ok: true, text: t.earned(added, t.tier[before.id]) + (after.id !== before.id ? ` ${t.upgraded(t.tier[after.id])}` : ''), code })
  }

  const button = (kind: Scan, label: string, primary = false) => (
    <Pressable testID={`scan-${kind}`} role="button" onPress={() => scan(kind)} style={primary ? styles.primary : styles.secondary}>
      <Text style={primary ? styles.primaryText : styles.secondaryText}>{label}</Text>
    </Pressable>
  )

  return (
    <ScrollView contentContainerStyle={styles.body} keyboardShouldPersistTaps="handled">
      <Text style={styles.h1}>{t.counterTitle}</Text>
      <Text style={styles.muted}>{t.counterIntro}</Text>
      <View style={styles.panel}>
        <Text style={styles.label}>{t.amount}</Text>
        <View style={styles.amountBox}>
          <TextInput aria-label={t.amount} value={amount} onChangeText={setAmount} keyboardType="number-pad" style={styles.amountInput} />
          <Text style={styles.muted}>₫</Text>
        </View>
        <Text style={styles.small}>{money(Number(amount.replace(/\D/g, '')) || 0, state.lang)}</Text>
      </View>
      {button('now', t.scanNow, true)}
      {result && (
        <View testID="scan-result" role="alert" style={[styles.notice, { backgroundColor: result.ok ? C.goodSoft : C.badSoft }]}>
          <Text style={[styles.noticeText, { color: result.ok ? C.good : C.bad }]}>{result.text}</Text>
          {result.code !== '' && (
            <Text style={styles.code} selectable>
              {t.scanned}: {result.code}
            </Text>
          )}
        </View>
      )}
      {button('again', t.scanAgain)}
      {button('old', t.scanOld)}
      {button('forged', t.scanForged)}
      <Pressable role="button" onPress={reset} style={[styles.secondary, { marginTop: 16 }]}>
        <Text style={styles.secondaryText}>{t.reset}</Text>
      </Pressable>
    </ScrollView>
  )
}

const styles = StyleSheet.create({
  screen: { flex: 1, backgroundColor: C.bg },
  top: { flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', paddingHorizontal: 16, paddingTop: 4 },
  brand: { color: C.brand, fontWeight: '800', fontSize: 15, letterSpacing: 0.3 },
  langButton: { minWidth: 44, minHeight: 44, alignItems: 'center', justifyContent: 'center' },
  langText: { color: C.brand, fontWeight: '700', fontSize: 15 },
  content: { flex: 1 },
  body: { padding: 16, paddingBottom: 32, gap: 12, maxWidth: 560, width: '100%', alignSelf: 'center' },
  row: { flexDirection: 'row', alignItems: 'center' },
  h1: { fontSize: 26, fontWeight: '700', color: C.ink },
  label: { fontSize: 16, fontWeight: '600', color: C.ink },
  muted: { fontSize: 15, color: C.muted, lineHeight: 21 },
  small: { fontSize: 13, color: C.muted, lineHeight: 18 },
  center: { textAlign: 'center', marginTop: 4 },
  memberCard: { backgroundColor: C.card, borderRadius: 20, padding: 20, alignItems: 'stretch' },
  cardSmall: { color: C.creamMuted, fontSize: 13, lineHeight: 18, textAlign: 'left' },
  cardName: { color: C.cream, fontSize: 20, fontWeight: '700', marginVertical: 2 },
  tierChip: { backgroundColor: C.cream, borderRadius: 14, paddingHorizontal: 12, paddingVertical: 5 },
  tierText: { color: C.card, fontWeight: '800', fontSize: 14 },
  points: { color: C.cream, fontSize: 40, fontWeight: '800', marginTop: 14, fontVariant: ['tabular-nums'] },
  pointsUnit: { fontSize: 18, fontWeight: '600', color: C.creamMuted },
  qrBox: { alignSelf: 'center', backgroundColor: '#fff', borderRadius: 14, padding: 10, marginTop: 14, marginBottom: 14 },
  timerTrack: { height: 4, borderRadius: 2, backgroundColor: '#4a382c', marginBottom: 8, overflow: 'hidden' },
  timerFill: { height: 4, backgroundColor: C.cream },
  notice: { borderRadius: 12, padding: 12 },
  noticeText: { fontSize: 15, fontWeight: '600', lineHeight: 21 },
  panel: { backgroundColor: C.paper, borderRadius: 14, padding: 14, borderWidth: 1, borderColor: C.line, gap: 4 },
  progressTrack: { height: 8, borderRadius: 4, backgroundColor: C.line, marginVertical: 6, overflow: 'hidden' },
  progressFill: { height: 8, borderRadius: 4, backgroundColor: C.brand },
  smallButton: { minHeight: 44, minWidth: 72, paddingHorizontal: 14, borderRadius: 10, backgroundColor: C.brand, alignItems: 'center', justifyContent: 'center' },
  smallButtonText: { color: '#fff', fontWeight: '700', fontSize: 15 },
  ghostButton: { minHeight: 44, paddingHorizontal: 12, alignItems: 'center', justifyContent: 'center' },
  ghostText: { color: C.muted, fontWeight: '600', fontSize: 15 },
  disabled: { opacity: 0.35 },
  historyRow: { flexDirection: 'row', alignItems: 'center', paddingVertical: 10 },
  rule: { borderTopWidth: 1, borderTopColor: C.line },
  delta: { fontSize: 17, fontWeight: '700', fontVariant: ['tabular-nums'] },
  amountBox: { flexDirection: 'row', alignItems: 'center', gap: 8, borderWidth: 1.5, borderColor: C.line, borderRadius: 10, paddingHorizontal: 12, minHeight: 48, marginTop: 6 },
  amountInput: { flex: 1, fontSize: 20, color: C.ink, paddingVertical: 8, fontVariant: ['tabular-nums'] },
  primary: { minHeight: 52, borderRadius: 12, backgroundColor: C.brand, alignItems: 'center', justifyContent: 'center', paddingHorizontal: 16 },
  primaryText: { color: '#fff', fontSize: 16, fontWeight: '700', textAlign: 'center' },
  secondary: { minHeight: 48, borderRadius: 12, borderWidth: 1, borderColor: C.line, backgroundColor: C.paper, alignItems: 'center', justifyContent: 'center', paddingHorizontal: 16 },
  secondaryText: { color: C.ink, fontSize: 15, fontWeight: '600', textAlign: 'center' },
  code: { marginTop: 6, fontSize: 12, color: C.muted, fontFamily: Platform.select({ ios: 'Menlo', android: 'monospace', default: 'monospace' }) },
  tabs: { flexDirection: 'row', borderTopWidth: 1, borderTopColor: C.line, backgroundColor: C.paper },
  tab: { flex: 1, alignItems: 'center', justifyContent: 'flex-start', paddingTop: 0, paddingBottom: 8, minHeight: 56 },
  tabMark: { height: 3, width: '60%', borderRadius: 2, marginBottom: 8 },
  tabText: { fontSize: 13, fontWeight: '600', color: C.muted, textAlign: 'center' },
})
