import AsyncStorage from '@react-native-async-storage/async-storage'
import { StatusBar } from 'expo-status-bar'
import { useCallback, useEffect, useRef, useState } from 'react'
import { Platform, Pressable, ScrollView, StyleSheet, Switch, Text, TextInput, View } from 'react-native'
import { SafeAreaProvider, SafeAreaView } from 'react-native-safe-area-context'
import { COMPANY, JOBS, type Item, type Job, type Lang, templateFor } from './src/checklists.ts'
import { createHeadOffice } from './src/headOffice.ts'
import { type Answer, problems, resultOf, summary } from './src/inspection.ts'
import { enqueue, flush, newId } from './src/outbox.ts'
import { seed } from './src/seed.ts'
import { KEY, load, save, type State } from './src/store.ts'
import { clock, STRINGS, type Strings } from './src/strings.ts'

type Screen = { name: 'today' } | { name: 'job'; jobId: string } | { name: 'outbox' }

const C = {
  bg: '#f4f5f2',
  card: '#ffffff',
  ink: '#17201b',
  muted: '#5b665f',
  line: '#dfe3dd',
  accent: '#15803d',
  accentSoft: '#e3f4e8',
  bad: '#b91c1c',
  badSoft: '#fdecec',
  warn: '#92400e',
  warnSoft: '#fdf3e1',
}

/** On the web build, ?lang=en, ?offline=1 and ?screen=job&job=J-1042 or ?screen=outbox open a given view. */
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
    if (s === 'job' && query.get('job')) return { name: 'job', jobId: query.get('job')! }
    return s === 'outbox' ? { name: 'outbox' } : { name: 'today' }
  })
  const office = useRef(createHeadOffice()).current
  const [online, setOnline] = useState(query.get('offline') !== '1')
  const [flaky, setFlaky] = useState(false)
  const [now, setNow] = useState(Date.now())
  const flushing = useRef(false)

  /** The stand-in office lives in memory: refill it with what this phone already sent. */
  const start = useCallback(
    (s: State) => {
      office.records.clear()
      for (const sent of s.sent) office.records.set(sent.id, { id: sent.id, jobId: sent.jobId, finishedAt: sent.sentAt, payload: null })
      setState(s)
    },
    [office],
  )

  useEffect(() => {
    load(AsyncStorage).then(async (loaded) => {
      const first = (await AsyncStorage.getItem(KEY)) === null
      const asked = query.get('lang')
      const lang: Lang = asked === 'en' || asked === 'vi' ? asked : loaded.lang
      start(first ? seed(new Date(), lang) : { ...loaded, lang })
    })
  }, [start])

  useEffect(() => {
    if (state) save(AsyncStorage, state)
  }, [state])

  office.online = online
  office.loseReplies = flaky ? 0.5 : 0

  const trySend = useCallback(
    async (force = false) => {
      if (!state || flushing.current || !state.outbox.length) return
      flushing.current = true
      const tried = new Set(state.outbox.map((e) => e.id))
      const result = await flush(state.outbox, office.send, Date.now(), force)
      flushing.current = false
      // Keep anything finished while the flush was running.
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

  return (
    <SafeAreaView style={styles.screen} edges={['top', 'left', 'right']}>
      <StatusBar style="dark" />
      <View style={styles.top}>
        <Text style={styles.brand} numberOfLines={1}>
          {COMPANY}
        </Text>
        <Pressable
          testID="lang"
          role="button"
          aria-label={t.languageName}
          onPress={() => update((s) => ({ ...s, lang: s.lang === 'vi' ? 'en' : 'vi' }))}
          style={styles.langButton}
        >
          <Text style={styles.langText}>{t.language}</Text>
        </Pressable>
      </View>
      <View style={styles.netBar}>
        <Pressable
          testID="network"
          role="switch"
          aria-checked={online}
          onPress={() => setOnline((o) => !o)}
          style={[styles.pill, { backgroundColor: online ? C.accentSoft : C.badSoft }]}
        >
          <View style={[styles.dot, { backgroundColor: online ? C.accent : C.bad }]} />
          <Text style={[styles.pillText, { color: online ? C.accent : C.bad }]}>{online ? t.online : t.offline}</Text>
        </Pressable>
        <Pressable testID="outbox" role="button" onPress={() => setScreen({ name: 'outbox' })} style={styles.pill}>
          <Text style={[styles.pillText, { color: state.outbox.length ? C.warn : C.muted }]}>{t.waiting(state.outbox.length)}</Text>
        </Pressable>
      </View>
      {screen.name === 'today' && <Today state={state} t={t} open={(jobId) => setScreen({ name: 'job', jobId })} />}
      {screen.name === 'job' && (
        <JobScreen
          state={state}
          t={t}
          job={JOBS.find((j) => j.id === screen.jobId) ?? JOBS[0]}
          back={() => setScreen({ name: 'today' })}
          update={update}
          onFinish={() => {
            setScreen({ name: 'today' })
            setTimeout(() => trySend(true), 0)
          }}
        />
      )}
      {screen.name === 'outbox' && (
        <Outbox
          state={state}
          t={t}
          now={now}
          records={office.records.size}
          flaky={flaky}
          setFlaky={setFlaky}
          back={() => setScreen({ name: 'today' })}
          sendNow={() => trySend(true)}
          reset={() => start(seed(new Date(), state.lang))}
        />
      )}
    </SafeAreaView>
  )
}

function status(state: State, job: Job, t: Strings): { text: string; color: string; bg: string } {
  const sent = state.sent.find((s) => s.jobId === job.id)
  if (sent) return { text: t.status.sent(clock(sent.sentAt)), color: C.accent, bg: C.accentSoft }
  if (state.finished[job.id]) return { text: t.status.queued, color: C.warn, bg: C.warnSoft }
  const s = summary(templateFor(job), state.answers[job.id] ?? {})
  if (s.answered) return { text: t.status.doing(s.answered, s.total), color: C.ink, bg: C.line }
  return { text: t.status.todo, color: C.muted, bg: C.bg }
}

function Today({ state, t, open }: { state: State; t: Strings; open: (jobId: string) => void }) {
  return (
    <ScrollView contentContainerStyle={styles.body}>
      <Text style={styles.h1}>{t.today}</Text>
      <Text style={styles.muted}>{t.jobs(JOBS.length)}</Text>
      {JOBS.map((job) => {
        const st = status(state, job, t)
        return (
          <Pressable key={job.id} testID={`job-${job.id}`} role="button" onPress={() => open(job.id)} style={styles.card}>
            <View style={styles.row}>
              <Text style={styles.time}>{job.time}</Text>
              <View style={[styles.chip, { backgroundColor: st.bg }]}>
                <Text style={[styles.chipText, { color: st.color }]}>{st.text}</Text>
              </View>
            </View>
            <Text style={styles.h2}>{job.site}</Text>
            <Text style={styles.muted}>{job.address}</Text>
            <Text style={styles.small}>
              {templateFor(job).title[state.lang]} · {job.id}
            </Text>
          </Pressable>
        )
      })}
      <Text style={[styles.small, styles.center]}>{t.sample}</Text>
    </ScrollView>
  )
}

function JobScreen(props: { state: State; t: Strings; job: Job; back: () => void; update: (fn: (s: State) => State) => void; onFinish: () => void }) {
  const { state, t, job, back, update, onFinish } = props
  const template = templateFor(job)
  const answers = state.answers[job.id] ?? {}
  const finishedAt = state.finished[job.id]
  const issues = problems(template, answers)
  const s = summary(template, answers)
  const label = (id: string) => template.items.find((i) => i.id === id)!.label[state.lang]
  const setAnswer = (itemId: string, patch: Partial<Answer>) =>
    update((st) => ({ ...st, answers: { ...st.answers, [job.id]: { ...st.answers[job.id], [itemId]: { ...st.answers[job.id]?.[itemId], ...patch } } } }))
  const finish = () =>
    update((st) => {
      const at = new Date().toISOString()
      return {
        ...st,
        finished: { ...st.finished, [job.id]: at },
        outbox: enqueue(st.outbox, { id: newId(), jobId: job.id, finishedAt: at, payload: { template: template.id, answers } }),
      }
    })

  return (
    <ScrollView contentContainerStyle={styles.body} keyboardShouldPersistTaps="handled">
      <Pressable role="button" onPress={back} style={styles.back}>
        <Text style={styles.backText}>‹ {t.back}</Text>
      </Pressable>
      <Text style={styles.h1}>{job.site}</Text>
      <Text style={styles.muted}>
        {template.title[state.lang]} · {job.time} · {job.address}
      </Text>
      <Text style={[styles.small, { marginBottom: 12 }]}>{t.savedHere}</Text>
      {template.items.map((item, index) => (
        <ItemCard
          key={item.id}
          index={index}
          item={item}
          answer={answers[item.id]}
          result={resultOf(template, item.id, answers[item.id])}
          lang={state.lang}
          t={t}
          locked={!!finishedAt}
          setAnswer={(patch) => setAnswer(item.id, patch)}
        />
      ))}
      <View style={styles.footer}>
        <Text style={styles.summary}>{t.summary(s.pass, s.fail, s.na)}</Text>
        {finishedAt ? (
          <Text style={styles.muted}>{t.finished(clock(finishedAt))}</Text>
        ) : (
          <>
            {issues.slice(0, 3).map((p) => (
              <Text key={p.itemId} style={styles.issue}>
                {t.problem(p, label(p.itemId))}
              </Text>
            ))}
            <Pressable
              testID="finish"
              role="button"
              aria-disabled={issues.length > 0}
              disabled={issues.length > 0}
              onPress={() => {
                finish()
                onFinish()
              }}
              style={[styles.primary, issues.length > 0 && styles.disabled]}
            >
              <Text style={styles.primaryText}>{t.finish}</Text>
            </Pressable>
          </>
        )}
      </View>
    </ScrollView>
  )
}

function ItemCard(props: { index: number; item: Item; answer?: Answer; result?: string; lang: Lang; t: Strings; locked: boolean; setAnswer: (patch: Partial<Answer>) => void }) {
  const { index, item, answer, result, lang, t, locked, setAnswer } = props
  const options = item.kind === 'check' ? (['pass', 'fail', 'na'] as const) : (['na'] as const)
  const failed = result === 'fail'
  return (
    <View style={[styles.card, failed && { borderColor: C.bad }]}>
      <Text style={styles.itemLabel}>
        {index + 1}. {item.label[lang]}
      </Text>
      {item.hint && <Text style={styles.small}>{item.hint[lang]}</Text>}
      <View style={styles.controls}>
        {item.kind === 'number' && (
          <View style={styles.readingBox}>
            <TextInput
              aria-label={`${t.reading}: ${item.label[lang]}`}
              value={answer?.result === 'na' ? '' : (answer?.value ?? '')}
              editable={!locked}
              onChangeText={(value) => setAnswer({ value, result: undefined })}
              keyboardType="numbers-and-punctuation"
              placeholder={t.reading}
              placeholderTextColor={C.muted}
              style={styles.readingInput}
            />
            <Text style={styles.unit}>{item.unit}</Text>
          </View>
        )}
        {options.map((option) => {
          const on = item.kind === 'check' ? answer?.result === option : answer?.result === 'na'
          const color = option === 'pass' ? C.accent : option === 'fail' ? C.bad : C.muted
          return (
            <Pressable
              key={option}
              role="radio"
              aria-checked={on}
              aria-disabled={locked}
              aria-label={option === 'na' ? t.naLong : t[option]}
              disabled={locked}
              onPress={() => setAnswer(item.kind === 'number' && on ? { result: undefined } : { result: option })}
              style={[styles.choice, on && { backgroundColor: color, borderColor: color }]}
            >
              <Text style={[styles.choiceText, { color: on ? '#fff' : color }]}>{t[option]}</Text>
            </Pressable>
          )
        })}
        {item.kind === 'number' && result && result !== 'na' && (
          <Text style={[styles.verdict, { color: result === 'pass' ? C.accent : C.bad }]}>{result === 'pass' ? t.pass : t.fail}</Text>
        )}
      </View>
      {failed && (
        <View style={{ marginTop: 10 }}>
          <Text style={styles.small}>{t.note}</Text>
          <TextInput
            aria-label={t.note}
            value={answer?.note ?? ''}
            editable={!locked}
            onChangeText={(note) => setAnswer({ note })}
            placeholder={t.notePlaceholder}
            placeholderTextColor={C.muted}
            multiline
            style={[styles.note, !answer?.note?.trim() && { borderColor: C.bad }]}
          />
        </View>
      )}
    </View>
  )
}

function Outbox(props: {
  state: State
  t: Strings
  now: number
  records: number
  flaky: boolean
  setFlaky: (v: boolean) => void
  back: () => void
  sendNow: () => void
  reset: () => void
}) {
  const { state, t, now, records, flaky, setFlaky, back, sendNow, reset } = props
  const site = (jobId: string) => JOBS.find((j) => j.id === jobId)?.site ?? jobId
  return (
    <ScrollView contentContainerStyle={styles.body}>
      <Pressable role="button" onPress={back} style={styles.back}>
        <Text style={styles.backText}>‹ {t.back}</Text>
      </Pressable>
      <Text style={styles.h1}>{t.outbox}</Text>
      {state.outbox.length === 0 && <Text style={styles.muted}>{t.outboxEmpty}</Text>}
      {state.outbox.map((e) => (
        <View key={e.id} style={[styles.card, { borderColor: C.warn }]}>
          <Text style={styles.h2}>{site(e.jobId)}</Text>
          <Text style={styles.muted}>{t.finished(clock(e.finishedAt))}</Text>
          <Text style={styles.muted}>
            {t.attempt(e.attempts)}
            {e.lastError ? ` (${t.reasons[e.lastError] ?? e.lastError})` : ''}
            {e.nextTryAt > now ? `, ${t.nextTry(Math.ceil((e.nextTryAt - now) / 1000))}` : ''}
          </Text>
          <Text style={styles.small}>#{e.id}</Text>
        </View>
      ))}
      {state.outbox.length > 0 && (
        <Pressable testID="send-now" role="button" onPress={sendNow} style={styles.primary}>
          <Text style={styles.primaryText}>{t.sendNow}</Text>
        </Pressable>
      )}
      <Text style={[styles.h2, { marginTop: 20 }]}>{t.sentList}</Text>
      {state.sent.map((s) => (
        <Text key={s.id} style={styles.sentRow}>
          {clock(s.sentAt)} · {site(s.jobId)}
        </Text>
      ))}
      <View style={[styles.card, { marginTop: 20 }]}>
        <Text style={styles.small}>{t.office(records)}</Text>
        <View style={[styles.row, { marginTop: 8 }]}>
          <Text style={[styles.muted, { flex: 1 }]}>{t.flaky}</Text>
          <Switch value={flaky} onValueChange={setFlaky} aria-label={t.flaky} trackColor={{ true: C.accent, false: '#9aa39c' }} />
        </View>
        <Text style={styles.small}>{t.flakyHint}</Text>
      </View>
      <Pressable role="button" onPress={reset} style={styles.secondary}>
        <Text style={styles.secondaryText}>{t.reset}</Text>
      </Pressable>
    </ScrollView>
  )
}

const styles = StyleSheet.create({
  screen: { flex: 1, backgroundColor: C.bg },
  top: { flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', paddingHorizontal: 16, paddingTop: 8, gap: 12 },
  brand: { flex: 1, color: C.ink, fontWeight: '700', fontSize: 13, letterSpacing: 0.2 },
  langButton: { minWidth: 44, minHeight: 44, alignItems: 'center', justifyContent: 'center' },
  langText: { color: C.accent, fontWeight: '700', fontSize: 15 },
  netBar: { flexDirection: 'row', gap: 8, paddingHorizontal: 16, paddingBottom: 8, borderBottomWidth: 1, borderBottomColor: C.line },
  pill: { flexDirection: 'row', alignItems: 'center', gap: 6, minHeight: 36, paddingHorizontal: 12, borderRadius: 18, backgroundColor: C.card, borderWidth: 1, borderColor: C.line },
  pillText: { fontSize: 14, fontWeight: '600' },
  dot: { width: 8, height: 8, borderRadius: 4 },
  body: { padding: 16, paddingBottom: 48, gap: 10, maxWidth: 640, width: '100%', alignSelf: 'center' },
  h1: { fontSize: 26, fontWeight: '700', color: C.ink },
  h2: { fontSize: 17, fontWeight: '700', color: C.ink, marginTop: 4 },
  muted: { color: C.muted, fontSize: 15, lineHeight: 21 },
  small: { color: C.muted, fontSize: 13, lineHeight: 18 },
  center: { textAlign: 'center', marginTop: 12 },
  card: { backgroundColor: C.card, borderRadius: 14, padding: 14, borderWidth: 1, borderColor: C.line },
  row: { flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap' },
  time: { fontSize: 15, fontWeight: '700', color: C.ink, fontVariant: ['tabular-nums'] },
  chip: { borderRadius: 12, paddingHorizontal: 10, paddingVertical: 4 },
  chipText: { fontSize: 13, fontWeight: '700' },
  back: { minHeight: 44, justifyContent: 'center', alignSelf: 'flex-start' },
  backText: { color: C.accent, fontSize: 16, fontWeight: '600' },
  itemLabel: { fontSize: 16, fontWeight: '600', color: C.ink, lineHeight: 22 },
  choice: { minHeight: 44, minWidth: 64, paddingHorizontal: 14, borderRadius: 10, borderWidth: 1.5, borderColor: C.line, alignItems: 'center', justifyContent: 'center' },
  choiceText: { fontSize: 15, fontWeight: '700' },
  readingBox: { flexDirection: 'row', alignItems: 'center', borderWidth: 1.5, borderColor: C.line, borderRadius: 10, paddingHorizontal: 10, minHeight: 44 },
  readingInput: { width: 70, fontSize: 17, color: C.ink, paddingVertical: 8 },
  unit: { color: C.muted, fontSize: 15 },
  controls: { flexDirection: 'row', alignItems: 'center', flexWrap: 'wrap', gap: 8, marginTop: 10 },
  verdict: { fontSize: 15, fontWeight: '700', marginLeft: 'auto' },
  note: { marginTop: 6, minHeight: 64, borderWidth: 1.5, borderColor: C.line, borderRadius: 10, padding: 10, fontSize: 15, color: C.ink, textAlignVertical: 'top' },
  footer: { marginTop: 6, gap: 8 },
  summary: { fontSize: 15, fontWeight: '700', color: C.ink },
  issue: { color: C.bad, fontSize: 14 },
  primary: { minHeight: 50, borderRadius: 12, backgroundColor: C.accent, alignItems: 'center', justifyContent: 'center', marginTop: 4 },
  primaryText: { color: '#fff', fontSize: 16, fontWeight: '700' },
  disabled: { opacity: 0.4 },
  secondary: { minHeight: 48, borderRadius: 12, borderWidth: 1, borderColor: C.line, alignItems: 'center', justifyContent: 'center', marginTop: 12 },
  secondaryText: { color: C.ink, fontSize: 15, fontWeight: '600' },
  sentRow: { color: C.ink, fontSize: 15, paddingVertical: 4, fontVariant: ['tabular-nums'] },
})
