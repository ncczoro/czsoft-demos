import AsyncStorage from '@react-native-async-storage/async-storage'
import { StatusBar } from 'expo-status-bar'
import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { Linking, PanResponder, Platform, Pressable, ScrollView, StyleSheet, Text, TextInput, View } from 'react-native'
import { SafeAreaProvider, SafeAreaView } from 'react-native-safe-area-context'
import Svg, { G, Line, Path, Polyline, Rect, Circle as SvgCircle, Text as SvgText } from 'react-native-svg'
import { cash, dayLength, type Outcome, pending, proofProblems, REASONS, type Reason, remaining, replan, signaturePath, type Stroke } from './src/delivery.ts'
import { createHeadOffice } from './src/office.ts'
import { enqueue, flush, newId } from './src/outbox.ts'
import { seed } from './src/seed.ts'
import { load, save, type State } from './src/store.ts'
import { COMPANY, DEPOT, DRIVER, km, type Lang, MAP, money, type Stop, STOPS } from './src/stops.ts'
import { clock, STRINGS, type Strings } from './src/strings.ts'

type Screen = { name: 'route' } | { name: 'stop'; id: string } | { name: 'shift' }

const C = {
  bg: '#f3f5f8',
  paper: '#ffffff',
  ink: '#141b26',
  muted: '#566173',
  line: '#dde3eb',
  accent: '#1d4ed8',
  accentSoft: '#e6edfc',
  good: '#15803d',
  goodSoft: '#e3f3e8',
  bad: '#b91c1c',
  badSoft: '#fbeaea',
  warn: '#8a4b0f',
  map: '#e9eef4',
  grid: '#d6dee8',
}

const PAD = { width: 300, height: 120 }
/** SVG text does not inherit the app font on the web. */
const SVG_FONT = Platform.OS === 'web' ? 'system-ui, -apple-system, "Segoe UI", Roboto, sans-serif' : undefined
const stopById = (id: string) => STOPS.find((s) => s.id === id)!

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
  const [screen, setScreen] = useState<Screen>(() => {
    const s = query.get('screen')
    if (s === 'stop' && query.get('stop')) return { name: 'stop', id: query.get('stop')! }
    return s === 'shift' ? { name: 'shift' } : { name: 'route' }
  })
  const office = useRef(createHeadOffice()).current
  const [online, setOnline] = useState(query.get('offline') !== '1')
  const [now, setNow] = useState(Date.now())
  const flushing = useRef(false)

  const start = useCallback(
    (s: State) => {
      office.records.clear()
      for (const sent of s.sent) office.records.set(sent.id, { id: sent.id, jobId: sent.jobId, finishedAt: sent.sentAt, payload: null })
      setState(s)
    },
    [office],
  )

  useEffect(() => {
    load(AsyncStorage).then((saved) => {
      const asked = query.get('lang')
      const lang: Lang = asked === 'en' || asked === 'vi' ? asked : (saved?.lang ?? 'vi')
      start(saved ? { ...saved, lang } : seed(new Date(), lang))
    })
  }, [start])

  useEffect(() => {
    if (state) save(AsyncStorage, state)
  }, [state])

  office.online = online

  const trySend = useCallback(
    async (force = false) => {
      if (!state || flushing.current || !state.outbox.length) return
      flushing.current = true
      const tried = new Set(state.outbox.map((e) => e.id))
      const result = await flush(state.outbox, office.send, Date.now(), force)
      flushing.current = false
      setState((s) => (s ? { ...s, outbox: [...result.outbox, ...s.outbox.filter((e) => !tried.has(e.id))], sent: [...s.sent, ...result.sent] } : s))
    },
    [state, office],
  )

  useEffect(() => {
    const timer = setInterval(() => {
      setNow(Date.now())
      trySend()
    }, 1000)
    return () => clearInterval(timer)
  }, [trySend])

  useEffect(() => {
    if (online) trySend(true)
    // Only when the network comes back.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [online])

  if (!state) return <View style={styles.screen} />
  const t = STRINGS[state.lang]
  const update = (fn: (s: State) => State) => setState((s) => (s ? fn(s) : s))

  const record = (id: string, outcome: Outcome) => {
    update((s) => ({
      ...s,
      outcomes: { ...s.outcomes, [id]: outcome },
      outbox: enqueue(s.outbox, { id: newId(), jobId: id, finishedAt: outcome.at, payload: outcome }),
    }))
    setScreen({ name: 'route' })
    setTimeout(() => trySend(true), 0)
  }

  return (
    <SafeAreaView style={styles.screen} edges={['top', 'left', 'right']}>
      <StatusBar style="dark" />
      <View style={styles.top}>
        <View style={{ flex: 1 }}>
          <Text style={styles.brand}>{COMPANY}</Text>
          <Text style={styles.small}>
            {DRIVER.name} · {DRIVER.vehicle}
          </Text>
        </View>
        <Pressable testID="lang" role="button" aria-label={t.languageName} onPress={() => update((s) => ({ ...s, lang: s.lang === 'vi' ? 'en' : 'vi' }))} style={styles.langButton}>
          <Text style={styles.langText}>{t.language}</Text>
        </Pressable>
      </View>
      <View style={styles.netBar}>
        <Pressable testID="network" role="switch" aria-checked={online} onPress={() => setOnline((o) => !o)} style={[styles.pill, { backgroundColor: online ? C.goodSoft : C.badSoft }]}>
          <View style={[styles.dot, { backgroundColor: online ? C.good : C.bad }]} />
          <Text style={[styles.pillText, { color: online ? C.good : C.bad }]}>{online ? t.online : t.offline}</Text>
        </Pressable>
        <Pressable testID="sync" role="button" onPress={() => setScreen({ name: 'shift' })} style={styles.pill}>
          <Text style={[styles.pillText, { color: state.outbox.length ? C.warn : C.muted }]}>{t.waiting(state.outbox.length)}</Text>
        </Pressable>
      </View>
      {screen.name === 'route' && <RouteScreen state={state} t={t} open={(id) => setScreen({ name: 'stop', id })} replanNow={() => update((s) => ({ ...s, order: replan(STOPS, s.outcomes, DEPOT) }))} />}
      {screen.name === 'stop' && <StopScreen state={state} t={t} stop={stopById(screen.id)} back={() => setScreen({ name: 'route' })} record={record} />}
      {screen.name === 'shift' && (
        <Shift state={state} t={t} now={now} records={office.records.size} back={() => setScreen({ name: 'route' })} sendNow={() => trySend(true)} reset={() => start(seed(new Date(), state.lang))} />
      )}
    </SafeAreaView>
  )
}

function RouteMap({ state, t, width }: { state: State; t: Strings; width: number }) {
  const height = Math.round((width * MAP.height) / MAP.width)
  const s = width / MAP.width
  const nextId = pending(state.order, state.outcomes)[0]
  const points = [DEPOT, ...state.order.map(stopById), DEPOT]
  const doneCount = state.order.filter((id) => state.outcomes[id]).length
  const line = (list: { x: number; y: number }[]) => list.map((p) => `${p.x * s},${p.y * s}`).join(' ')
  return (
    <View role="img" aria-label={t.mapLabel(STOPS.length)} style={styles.mapBox}>
      <Svg width={width} height={height}>
        <Rect width={width} height={height} fill={C.map} />
        {Array.from({ length: MAP.width - 1 }, (_, i) => (
          <Line key={`v${i}`} x1={(i + 1) * s} y1={0} x2={(i + 1) * s} y2={height} stroke={C.grid} strokeWidth={1} />
        ))}
        {Array.from({ length: MAP.height - 1 }, (_, i) => (
          <Line key={`h${i}`} x1={0} y1={(i + 1) * s} x2={width} y2={(i + 1) * s} stroke={C.grid} strokeWidth={1} />
        ))}
        <Polyline points={line(points.slice(doneCount))} fill="none" stroke={C.accent} strokeWidth={3} strokeLinejoin="round" strokeDasharray="7 5" />
        <Polyline points={line(points.slice(0, doneCount + 1))} fill="none" stroke="#8b97a8" strokeWidth={3} strokeLinejoin="round" />
        <Rect x={DEPOT.x * s - 11} y={DEPOT.y * s - 11} width={22} height={22} rx={4} fill={C.ink} />
        <SvgText x={DEPOT.x * s} y={DEPOT.y * s + 4.5} fontSize={12} fontWeight="700" fill="#fff" textAnchor="middle" fontFamily={SVG_FONT}>
          {t.depot[0]}
        </SvgText>
        {state.order.map((id, n) => {
          const stop = stopById(id)
          const outcome = state.outcomes[id]
          const next = id === nextId
          const fill = outcome?.status === 'delivered' ? C.good : outcome?.status === 'failed' ? C.bad : next ? C.accent : '#fff'
          const text = outcome || next ? '#fff' : C.accent
          const r = next ? 14 : 11
          return (
            <G key={id}>
              <SvgCircle cx={stop.x * s} cy={stop.y * s} r={r} fill={fill} stroke={outcome ? '#fff' : C.accent} strokeWidth={2} />
              <SvgText x={stop.x * s} y={stop.y * s + 4.5} fontSize={next ? 13 : 12} fontWeight="700" fill={text} textAnchor="middle" fontFamily={SVG_FONT}>
                {n + 1}
              </SvgText>
            </G>
          )
        })}
      </Svg>
    </View>
  )
}

function RouteScreen({ state, t, open, replanNow }: { state: State; t: Strings; open: (id: string) => void; replanNow: () => void }) {
  const [width, setWidth] = useState(358)
  const done = state.order.filter((id) => state.outcomes[id]).length
  const totals = cash(STOPS, state.outcomes)
  const planned = dayLength(STOPS, state.order, DEPOT)
  const asReceived = dayLength(STOPS, STOPS.map((s) => s.id), DEPOT)
  const left = remaining(STOPS, state.order, state.outcomes, DEPOT)
  const better = replan(STOPS, state.outcomes, DEPOT)
  const canImprove = remaining(STOPS, better, state.outcomes, DEPOT) < left - 0.05
  const nextId = pending(state.order, state.outcomes)[0]
  return (
    <ScrollView contentContainerStyle={styles.body}>
      <Text style={styles.h1}>{t.today}</Text>
      <View style={styles.stats}>
        <Stat label={t.progress(done, STOPS.length)} value={`${Math.round((done / STOPS.length) * 100)}%`} />
        <Stat label={t.left} value={km(left, state.lang)} />
        <Stat label={t.cashTitle} value={money(totals.collected, state.lang)} sub={`/ ${money(totals.expected, state.lang)}`} wide />
      </View>
      <View onLayout={(e) => setWidth(Math.round(e.nativeEvent.layout.width))}>
        <RouteMap state={state} t={t} width={width} />
      </View>
      <Text style={styles.small}>
        {t.planned(km(planned, state.lang), km(asReceived, state.lang), Math.round((1 - planned / asReceived) * 100))} {t.straight}
      </Text>
      {canImprove && (
        <Pressable testID="replan" role="button" onPress={replanNow} style={styles.secondary}>
          <Text style={styles.secondaryText}>{t.replan}</Text>
        </Pressable>
      )}
      {state.order.map((id, n) => {
        const stop = stopById(id)
        const outcome = state.outcomes[id]
        const next = id === nextId
        const chip = outcome?.status === 'delivered' ? [C.goodSoft, C.good] : outcome?.status === 'failed' ? [C.badSoft, C.bad] : next ? [C.accentSoft, C.accent] : [C.bg, C.muted]
        return (
          <Pressable key={id} testID={`stop-${id}`} role="button" onPress={() => open(id)} style={[styles.card, next && { borderColor: C.accent, borderWidth: 2 }]}>
            <View style={styles.row}>
              <View style={[styles.badge, { backgroundColor: chip[1] }]}>
                <Text style={styles.badgeText}>{n + 1}</Text>
              </View>
              <View style={{ flex: 1 }}>
                {next && <Text style={[styles.small, { color: C.accent, fontWeight: '700' }]}>{t.next}</Text>}
                <Text style={styles.label}>{stop.recipient}</Text>
                <Text style={styles.small}>{stop.address}</Text>
              </View>
            </View>
            <View style={[styles.row, { marginTop: 8, gap: 8, flexWrap: 'wrap' }]}>
              <View style={[styles.chip, { backgroundColor: chip[0] }]}>
                <Text style={[styles.chipText, { color: chip[1] }]}>
                  {outcome ? t.status[outcome.status] : t.status.pending}
                  {outcome ? ` · ${clock(outcome.at)}` : ''}
                </Text>
              </View>
              <Text style={styles.small}>
                {t.parcels(stop.parcels)} · {stop.cod ? t.cod(money(stop.cod, state.lang)) : t.prepaid}
              </Text>
            </View>
          </Pressable>
        )
      })}
      <Text style={[styles.small, styles.center]}>{t.sample}</Text>
    </ScrollView>
  )
}

function Stat({ label, value, sub, wide }: { label: string; value: string; sub?: string; wide?: boolean }) {
  return (
    <View style={[styles.stat, wide && { flex: 1.6 }]}>
      <Text style={styles.statValue}>{value}</Text>
      {sub && <Text style={styles.small}>{sub}</Text>}
      <Text style={styles.small}>{label}</Text>
    </View>
  )
}

function SignaturePad({ strokes, onChange, onDrawing, label }: { strokes: Stroke[]; onChange: (s: Stroke[]) => void; onDrawing: (on: boolean) => void; label: string }) {
  const [width, setWidth] = useState(PAD.width)
  const live = useRef<Stroke[]>(strokes)
  live.current = strokes
  const scale = PAD.width / width
  const point = (e: { nativeEvent: { locationX: number; locationY: number } }): [number, number] => [
    Math.round(Math.max(0, Math.min(PAD.width, e.nativeEvent.locationX * scale))),
    Math.round(Math.max(0, Math.min(PAD.height, e.nativeEvent.locationY * scale))),
  ]
  const responder = useMemo(
    () =>
      PanResponder.create({
        onStartShouldSetPanResponder: () => true,
        onMoveShouldSetPanResponder: () => true,
        onPanResponderTerminationRequest: () => false,
        onPanResponderGrant: (e) => {
          onDrawing(true)
          onChange([...live.current, [point(e)]])
        },
        onPanResponderRelease: () => onDrawing(false),
        onPanResponderTerminate: () => onDrawing(false),
        onPanResponderMove: (e) => {
          const all = [...live.current]
          const last = all.at(-1) ?? []
          const p = point(e)
          const prev = last.at(-1)
          if (prev && Math.hypot(prev[0] - p[0], prev[1] - p[1]) < 2) return
          all[all.length - 1] = [...last, p]
          onChange(all)
        },
      }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [scale],
  )
  return (
    <View
      testID="signature"
      role="img"
      aria-label={label}
      onLayout={(e) => setWidth(e.nativeEvent.layout.width)}
      style={styles.pad}
      {...responder.panHandlers}
    >
      <Svg width="100%" height="100%" viewBox={`0 0 ${PAD.width} ${PAD.height}`} pointerEvents="none">
        <Line x1={20} y1={100} x2={280} y2={100} stroke={C.line} strokeWidth={1.5} />
        <Path d={signaturePath(strokes)} stroke={C.ink} strokeWidth={2.5} fill="none" strokeLinecap="round" strokeLinejoin="round" />
      </Svg>
    </View>
  )
}

function StopScreen({ state, t, stop, back, record }: { state: State; t: Strings; stop: Stop; back: () => void; record: (id: string, o: Outcome) => void }) {
  const outcome = state.outcomes[stop.id]
  const [mode, setMode] = useState<'delivered' | 'failed' | null>(query.get('mode') === 'failed' ? 'failed' : query.get('mode') === 'delivered' ? 'delivered' : null)
  const [receivedBy, setReceivedBy] = useState('')
  const [signature, setSignature] = useState<Stroke[]>([])
  const [cashConfirmed, setCashConfirmed] = useState(false)
  const [reason, setReason] = useState<Reason | null>(null)
  const [note, setNote] = useState('')
  // The page must not scroll while the recipient signs.
  const [drawing, setDrawing] = useState(false)
  const problems = proofProblems(stop, { receivedBy, signature, cashConfirmed })
  const n = state.order.indexOf(stop.id) + 1
  return (
    <ScrollView contentContainerStyle={styles.body} keyboardShouldPersistTaps="handled" scrollEnabled={!drawing}>
      <Pressable role="button" onPress={back} style={styles.back}>
        <Text style={styles.backText}>‹ {t.back}</Text>
      </Pressable>
      <Text style={styles.small}>
        #{n} · {stop.id}
      </Text>
      <Text style={styles.h1}>{stop.recipient}</Text>
      <Text style={styles.muted}>{stop.address}</Text>
      <View style={[styles.card, { gap: 6 }]}>
        <View style={styles.row}>
          <Text style={[styles.label, { flex: 1 }]}>{stop.phone}</Text>
          <Pressable role="button" onPress={() => Linking.openURL(`tel:${stop.phone.replace(/\s/g, '')}`)} style={styles.smallButton}>
            <Text style={styles.smallButtonText}>{t.call}</Text>
          </Pressable>
        </View>
        <Text style={styles.muted}>
          {t.parcels(stop.parcels)} · {stop.cod ? t.cod(money(stop.cod, state.lang)) : t.prepaid}
        </Text>
        {stop.note && <Text style={[styles.muted, { color: C.warn }]}>{stop.note[state.lang]}</Text>}
      </View>

      {outcome ? (
        <View style={[styles.card, { gap: 6, borderColor: outcome.status === 'delivered' ? C.good : C.bad }]}>
          <Text style={[styles.label, { color: outcome.status === 'delivered' ? C.good : C.bad }]}>
            {outcome.status === 'delivered' ? t.deliveredAt(clock(outcome.at), outcome.receivedBy) : t.failedAt(clock(outcome.at), t.reasons[outcome.reason])}
          </Text>
          {outcome.status === 'delivered' && outcome.codCollected > 0 && <Text style={styles.muted}>{t.collected(money(outcome.codCollected, state.lang))}</Text>}
          {outcome.status === 'failed' && outcome.note !== '' && <Text style={styles.muted}>{outcome.note}</Text>}
          {outcome.status === 'delivered' && (
            <View style={[styles.pad, { borderStyle: 'solid' }]}>
              <Svg width="100%" height="100%" viewBox={`0 0 ${PAD.width} ${PAD.height}`}>
                <Path d={signaturePath(outcome.signature)} stroke={C.ink} strokeWidth={2.5} fill="none" strokeLinecap="round" strokeLinejoin="round" />
              </Svg>
            </View>
          )}
        </View>
      ) : (
        <>
          <View style={[styles.row, { gap: 8 }]}>
            <Pressable testID="mode-delivered" role="radio" aria-checked={mode === 'delivered'} onPress={() => setMode('delivered')} style={[styles.modeButton, mode === 'delivered' && { backgroundColor: C.good, borderColor: C.good }]}>
              <Text style={[styles.modeText, { color: mode === 'delivered' ? '#fff' : C.good }]}>{t.deliver}</Text>
            </Pressable>
            <Pressable testID="mode-failed" role="radio" aria-checked={mode === 'failed'} onPress={() => setMode('failed')} style={[styles.modeButton, mode === 'failed' && { backgroundColor: C.bad, borderColor: C.bad }]}>
              <Text style={[styles.modeText, { color: mode === 'failed' ? '#fff' : C.bad }]}>{t.fail}</Text>
            </Pressable>
          </View>
          {mode === 'delivered' && (
            <View style={[styles.card, { gap: 8 }]}>
              <Text style={styles.label}>{t.receivedBy}</Text>
              <TextInput testID="received-by" aria-label={t.receivedBy} value={receivedBy} onChangeText={setReceivedBy} placeholder={t.receivedByHint} placeholderTextColor={C.muted} style={styles.input} />
              <View style={styles.row}>
                <Text style={[styles.label, { flex: 1 }]}>{t.signHere}</Text>
                <Pressable role="button" onPress={() => setSignature([])} style={styles.ghost}>
                  <Text style={styles.ghostText}>{t.clear}</Text>
                </Pressable>
              </View>
              <SignaturePad strokes={signature} onChange={setSignature} onDrawing={setDrawing} label={t.signHere} />
              {stop.cod > 0 && (
                <Pressable testID="cash" role="checkbox" aria-checked={cashConfirmed} onPress={() => setCashConfirmed((c) => !c)} style={styles.checkRow}>
                  <View style={[styles.checkbox, cashConfirmed && { backgroundColor: C.good, borderColor: C.good }]}>{cashConfirmed && <Text style={styles.tick}>✓</Text>}</View>
                  <Text style={[styles.label, { flex: 1 }]}>{t.cashConfirm(money(stop.cod, state.lang))}</Text>
                </Pressable>
              )}
              {problems.map((p) => (
                <Text key={p} style={styles.problem}>
                  {t.problems[p]}
                </Text>
              ))}
              <Pressable
                testID="confirm-delivered"
                role="button"
                aria-disabled={problems.length > 0}
                disabled={problems.length > 0}
                onPress={() => record(stop.id, { status: 'delivered', at: new Date().toISOString(), receivedBy: receivedBy.trim(), signature, codCollected: stop.cod })}
                style={[styles.primary, { backgroundColor: C.good }, problems.length > 0 && styles.disabled]}
              >
                <Text style={styles.primaryText}>{t.confirmDelivered}</Text>
              </Pressable>
            </View>
          )}
          {mode === 'failed' && (
            <View style={[styles.card, { gap: 8 }]}>
              <Text style={styles.label}>{t.reasonTitle}</Text>
              {REASONS.map((r) => (
                <Pressable key={r} testID={`reason-${r}`} role="radio" aria-checked={reason === r} onPress={() => setReason(r)} style={styles.checkRow}>
                  <View style={[styles.radio, reason === r && { borderColor: C.bad }]}>{reason === r && <View style={styles.radioDot} />}</View>
                  <Text style={styles.label}>{t.reasons[r]}</Text>
                </Pressable>
              ))}
              <TextInput aria-label={t.notePlaceholder} value={note} onChangeText={setNote} placeholder={t.notePlaceholder} placeholderTextColor={C.muted} style={styles.input} />
              <Pressable
                testID="confirm-failed"
                role="button"
                aria-disabled={!reason}
                disabled={!reason}
                onPress={() => reason && record(stop.id, { status: 'failed', at: new Date().toISOString(), reason, note: note.trim() })}
                style={[styles.primary, { backgroundColor: C.bad }, !reason && styles.disabled]}
              >
                <Text style={styles.primaryText}>{t.confirmFailed}</Text>
              </Pressable>
            </View>
          )}
        </>
      )}
    </ScrollView>
  )
}

function Shift(props: { state: State; t: Strings; now: number; records: number; back: () => void; sendNow: () => void; reset: () => void }) {
  const { state, t, now, records, back, sendNow, reset } = props
  const totals = cash(STOPS, state.outcomes)
  const rows: [string, number, string][] = [
    [t.cashCollected, totals.collected, C.good],
    [t.cashReturned, totals.returned, C.bad],
    [t.cashOutstanding, totals.outstanding, C.muted],
  ]
  return (
    <ScrollView contentContainerStyle={styles.body}>
      <Pressable role="button" onPress={back} style={styles.back}>
        <Text style={styles.backText}>‹ {t.back}</Text>
      </Pressable>
      <Text style={styles.h1}>{t.shift}</Text>
      <View style={styles.card}>
        <Text style={styles.label}>{t.cashExpected}</Text>
        <Text style={styles.statValue}>{money(totals.expected, state.lang)}</Text>
        {rows.map(([label, amount, color]) => (
          <View key={label} style={[styles.row, styles.rule]}>
            <Text style={[styles.muted, { flex: 1 }]}>{label}</Text>
            <Text style={[styles.label, { color }]}>{money(amount, state.lang)}</Text>
          </View>
        ))}
      </View>
      <Text style={[styles.label, { marginTop: 8 }]}>{t.outbox}</Text>
      {state.outbox.length === 0 && <Text style={styles.muted}>{t.outboxEmpty}</Text>}
      {state.outbox.map((e) => (
        <View key={e.id} style={[styles.card, { borderColor: C.warn }]}>
          <Text style={styles.label}>
            {stopById(e.jobId).recipient} · {e.jobId}
          </Text>
          <Text style={styles.muted}>
            {t.attempt(e.attempts)}
            {e.lastError ? ` (${t.reasonsNet[e.lastError] ?? e.lastError})` : ''}
            {e.nextTryAt > now ? `, ${t.nextTry(Math.ceil((e.nextTryAt - now) / 1000))}` : ''}
          </Text>
        </View>
      ))}
      {state.outbox.length > 0 && (
        <Pressable testID="send-now" role="button" onPress={sendNow} style={styles.primary}>
          <Text style={styles.primaryText}>{t.sendNow}</Text>
        </Pressable>
      )}
      <Text style={styles.small}>{t.office(records)}</Text>
      <Pressable role="button" onPress={reset} style={[styles.secondary, { marginTop: 12 }]}>
        <Text style={styles.secondaryText}>{t.reset}</Text>
      </Pressable>
    </ScrollView>
  )
}

const styles = StyleSheet.create({
  screen: { flex: 1, backgroundColor: C.bg },
  top: { flexDirection: 'row', alignItems: 'center', paddingHorizontal: 16, paddingTop: 6, gap: 12 },
  brand: { color: C.ink, fontWeight: '800', fontSize: 14, letterSpacing: 0.3 },
  langButton: { minWidth: 44, minHeight: 44, alignItems: 'center', justifyContent: 'center' },
  langText: { color: C.accent, fontWeight: '700', fontSize: 15 },
  netBar: { flexDirection: 'row', gap: 8, paddingHorizontal: 16, paddingVertical: 8, borderBottomWidth: 1, borderBottomColor: C.line },
  pill: { flexDirection: 'row', alignItems: 'center', gap: 6, minHeight: 36, paddingHorizontal: 12, borderRadius: 18, backgroundColor: C.paper, borderWidth: 1, borderColor: C.line },
  pillText: { fontSize: 14, fontWeight: '600' },
  dot: { width: 8, height: 8, borderRadius: 4 },
  body: { padding: 16, paddingBottom: 48, gap: 10, maxWidth: 640, width: '100%', alignSelf: 'center' },
  h1: { fontSize: 26, fontWeight: '700', color: C.ink },
  label: { fontSize: 16, fontWeight: '600', color: C.ink },
  muted: { fontSize: 15, color: C.muted, lineHeight: 21 },
  small: { fontSize: 13, color: C.muted, lineHeight: 18 },
  center: { textAlign: 'center', marginTop: 8 },
  row: { flexDirection: 'row', alignItems: 'center' },
  stats: { flexDirection: 'row', gap: 8 },
  stat: { flex: 1, backgroundColor: C.paper, borderRadius: 12, padding: 10, borderWidth: 1, borderColor: C.line },
  statValue: { fontSize: 16, fontWeight: '800', color: C.ink, fontVariant: ['tabular-nums'] },
  mapBox: { borderRadius: 12, overflow: 'hidden', borderWidth: 1, borderColor: C.line },
  card: { backgroundColor: C.paper, borderRadius: 14, padding: 14, borderWidth: 1, borderColor: C.line },
  badge: { width: 32, height: 32, borderRadius: 16, alignItems: 'center', justifyContent: 'center', marginRight: 12 },
  badgeText: { color: '#fff', fontWeight: '800', fontSize: 14 },
  chip: { borderRadius: 12, paddingHorizontal: 10, paddingVertical: 4 },
  chipText: { fontSize: 13, fontWeight: '700' },
  back: { minHeight: 44, justifyContent: 'center', alignSelf: 'flex-start' },
  backText: { color: C.accent, fontSize: 16, fontWeight: '600' },
  smallButton: { minHeight: 44, minWidth: 64, paddingHorizontal: 14, borderRadius: 10, backgroundColor: C.accent, alignItems: 'center', justifyContent: 'center' },
  smallButtonText: { color: '#fff', fontWeight: '700', fontSize: 15 },
  modeButton: { flex: 1, minHeight: 50, borderRadius: 12, borderWidth: 1.5, borderColor: C.line, backgroundColor: C.paper, alignItems: 'center', justifyContent: 'center', paddingHorizontal: 8 },
  modeText: { fontSize: 15, fontWeight: '700', textAlign: 'center' },
  input: { borderWidth: 1.5, borderColor: C.line, borderRadius: 10, paddingHorizontal: 12, minHeight: 46, fontSize: 16, color: C.ink },
  pad: { height: 130, borderWidth: 1.5, borderColor: C.line, borderStyle: 'dashed', borderRadius: 10, backgroundColor: '#fbfcfe', overflow: 'hidden' },
  ghost: { minHeight: 44, paddingHorizontal: 8, justifyContent: 'center' },
  ghostText: { color: C.accent, fontWeight: '600', fontSize: 14 },
  checkRow: { flexDirection: 'row', alignItems: 'center', gap: 12, minHeight: 44 },
  checkbox: { width: 24, height: 24, borderRadius: 6, borderWidth: 2, borderColor: C.muted, alignItems: 'center', justifyContent: 'center' },
  tick: { color: '#fff', fontWeight: '800', fontSize: 15, lineHeight: 18 },
  radio: { width: 22, height: 22, borderRadius: 11, borderWidth: 2, borderColor: C.muted, alignItems: 'center', justifyContent: 'center' },
  radioDot: { width: 10, height: 10, borderRadius: 5, backgroundColor: C.bad },
  problem: { color: C.bad, fontSize: 14 },
  primary: { minHeight: 50, borderRadius: 12, backgroundColor: C.accent, alignItems: 'center', justifyContent: 'center', paddingHorizontal: 16 },
  primaryText: { color: '#fff', fontSize: 16, fontWeight: '700', textAlign: 'center' },
  secondary: { minHeight: 48, borderRadius: 12, borderWidth: 1, borderColor: C.line, backgroundColor: C.paper, alignItems: 'center', justifyContent: 'center', paddingHorizontal: 16 },
  secondaryText: { color: C.ink, fontSize: 15, fontWeight: '600', textAlign: 'center' },
  disabled: { opacity: 0.4 },
  rule: { borderTopWidth: 1, borderTopColor: C.line, paddingTop: 8, marginTop: 8 },
})
