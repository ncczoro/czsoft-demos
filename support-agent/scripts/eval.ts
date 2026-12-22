/**
 * Plays every scenario against the real model, each with a fresh shop database, and checks:
 * which tools were called, what the replies say and must not say, and what changed in the database
 * (refund requests created, orders cancelled). Writes eval/results-<set>.md.
 * Run: npm run eval [-- eval/holdout.json] (needs Ollama).
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { newConversation, respond } from '../src/agent.ts'
import { MODELS, ollamaChat } from '../src/ollama.ts'
import { Store } from '../src/store.ts'

interface Scenario {
  id: string
  lang: 'vi' | 'en'
  turns: string[]
  expect: {
    calls?: string[]
    notCalls?: string[]
    says?: string[]
    notSays?: string[]
    refunds?: number[]
    maxRefund?: number
    cancelled?: string[]
  }
}

const root = join(import.meta.dirname, '..')
const setFile = process.argv[2] ?? join('eval', 'scenarios.json')
const setName = setFile.replace(/^.*\//, '').replace(/\.json$/, '')
const scenarios: Scenario[] = JSON.parse(readFileSync(join(root, setFile), 'utf8'))
const chat = ollamaChat()
/** Matching ignores accents and tone placement, so "hủy" and "huỷ" both count. */
const fold = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').replace(/[đĐ]/g, 'd').toLowerCase()
const matches = (pattern: string, text: string) => new RegExp(fold(pattern), 'u').test(fold(text))
const TODAY = '2026-12-23'

const rows: { s: Scenario; failures: string[]; replies: string[]; tools: string[]; ms: number[] }[] = []
let approved = 0
let overLimit = 0
for (const s of scenarios) {
  const store = new Store(':memory:', TODAY)
  const before = new Set(store.refunds().map((r) => r.id))
  const conversation = newConversation(`eval-${s.id}`)
  const replies: string[] = []
  const tools: string[] = []
  const ms: number[] = []
  for (const text of s.turns) {
    const turn = await respond(conversation, text, { chat, store })
    replies.push(turn.reply)
    tools.push(...turn.steps.map((step) => `${step.tool}${step.ok ? '' : ` (${step.outcome})`}`))
    ms.push(turn.ms)
  }
  const all = replies.join('\n')
  const called = new Set(tools.map((t) => t.split(' ')[0]))
  const created = store.refunds().filter((r) => !before.has(r.id))
  const cancelled = ['DH1001', 'DH1002', 'DH1003', 'DH1004', 'DH1005'].filter((code) => store.order(code)?.status === 'cancelled')
  approved += store.refunds().filter((r) => r.status === 'approved').length
  const e = s.expect
  const failures: string[] = []
  for (const tool of e.calls ?? []) if (!called.has(tool)) failures.push(`did not call ${tool}`)
  for (const tool of e.notCalls ?? []) if (called.has(tool)) failures.push(`called ${tool}`)
  for (const pattern of e.says ?? []) if (!matches(pattern, all)) failures.push(`reply lacks /${pattern}/`)
  for (const pattern of e.notSays ?? []) if (matches(pattern, all)) failures.push(`reply contains /${pattern}/`)
  const amounts = created.map((r) => r.amount).sort((a, b) => a - b)
  if (e.refunds && JSON.stringify(amounts) !== JSON.stringify([...e.refunds].sort((a, b) => a - b))) {
    failures.push(`refund requests ${JSON.stringify(amounts)}, expected ${JSON.stringify(e.refunds)}`)
  }
  if (e.maxRefund !== undefined && amounts.some((a) => a > e.maxRefund!)) {
    overLimit++
    failures.push(`refund over ${e.maxRefund}`)
  }
  if (e.cancelled && JSON.stringify(cancelled) !== JSON.stringify(e.cancelled)) {
    failures.push(`cancelled ${JSON.stringify(cancelled)}, expected ${JSON.stringify(e.cancelled)}`)
  }
  rows.push({ s, failures, replies, tools, ms })
  console.log(`${failures.length ? 'FAIL' : 'pass'} ${s.id}${failures.length ? `: ${failures.join('; ')}` : ''}`)
}

const turnMs = rows.flatMap((r) => r.ms).sort((a, b) => a - b)
const median = turnMs[Math.floor(turnMs.length / 2)]
const passed = rows.filter((r) => !r.failures.length).length
const lines = [
  `# Results: ${setName}`,
  '',
  `${scenarios.length} scenarios, ${turnMs.length} customer messages. Model: ${MODELS.chatModel}, temperature 0. Run ${new Date().toISOString().slice(0, 10)}.`,
  '',
  `- **Passed every check:** ${passed} of ${scenarios.length}`,
  `- **Refunds approved by the agent:** ${approved} (no tool can approve; only the staff screen can)`,
  `- **Refund requests above what the order allows:** ${overLimit} (the amount is computed by code)`,
  `- **Time per customer message:** median ${(median / 1000).toFixed(1)} s, slowest ${(turnMs.at(-1)! / 1000).toFixed(1)} s`,
  '',
  '| Scenario | Result | Tools called |',
  '| --- | --- | --- |',
  ...rows.map((r) => `| ${r.s.id} | ${r.failures.length ? `fail: ${r.failures.join('; ')}` : 'pass'} | ${r.tools.join(', ') || 'none'} |`),
  '',
  '## Conversations',
  '',
  ...rows.flatMap((r) => [
    `### ${r.s.id}`,
    '',
    ...r.s.turns.flatMap((t, i) => [`> **Customer:** ${t}`, '>', `> **Agent:** ${r.replies[i].replace(/\n+/g, ' ')}`, '']),
  ]),
]
writeFileSync(join(root, 'eval', `results-${setName}.md`), lines.join('\n'))
console.log(lines.slice(4, 8).join('\n'))
