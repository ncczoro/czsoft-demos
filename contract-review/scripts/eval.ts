/**
 * Reviews every contract in a set with the real model and compares each extracted term with the true value,
 * the checklist flags with the flags the true values give, and checks that quotes are really in the contract.
 * Writes eval/results-<set>.md. Run: npm run eval [-- eval/holdout.json] (needs Ollama).
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { checklist } from '../src/checklist.ts'
import { FIELD_NAMES, type FieldName, type Fields } from '../src/fields.ts'
import { MODELS, ollamaGenerate } from '../src/ollama.ts'
import { review } from '../src/review.ts'

const root = join(import.meta.dirname, '..')
const setFile = process.argv[2] ?? join('eval', 'contracts.json')
const setName = setFile.replace(/^.*\//, '').replace(/\.json$/, '')
const set: { file: string; truth: Fields }[] = JSON.parse(readFileSync(join(root, setFile), 'utf8'))
const generate = ollamaGenerate()

/** Names compare without case and without the "(DỮ LIỆU MẪU)" sample-data marker, which is not part of a name. */
const companyName = (s: string) =>
  s
    .normalize('NFC')
    .toUpperCase()
    .replace(/\(DỮ LIỆU MẪU\)/g, '')
    .replace(/[\s.]+$/, '')
    .trim()
const same = (a: unknown, b: unknown) => (typeof a === 'string' && typeof b === 'string' ? companyName(a) === companyName(b) : a === b)

const perField = Object.fromEntries(FIELD_NAMES.map((n) => [n, 0])) as Record<FieldName, number>
const misses: string[] = []
let flagsRight = 0
let quoted = 0
let quotedFound = 0
const times: number[] = []
for (const { file, truth } of set) {
  const text = readFileSync(join(root, 'contracts', file), 'utf8')
  const r = await review(text, generate)
  times.push(r.ms)
  const wrong: string[] = []
  for (const name of FIELD_NAMES) {
    if (same(r.values[name], truth[name])) perField[name]++
    else wrong.push(`${name}: got ${JSON.stringify(r.values[name])}, expected ${JSON.stringify(truth[name])}`)
    const f = r.fields[name]
    if (f.evidence !== 'absent') {
      quoted++
      if (f.evidence === 'found') quotedFound++
      else wrong.push(`${name}: quote ${f.evidence === 'off-topic' ? 'not about this term' : 'not in the contract'}: "${f.quote.slice(0, 80)}"`)
    }
  }
  const got = r.flags.map((f) => f.id).sort()
  const expected = checklist(truth)
    .map((f) => f.id)
    .sort()
  if (JSON.stringify(got) === JSON.stringify(expected)) flagsRight++
  else wrong.push(`flags: got [${got.join(', ')}], expected [${expected.join(', ')}]`)
  console.log(`${file}: ${FIELD_NAMES.length - wrong.filter((w) => !w.startsWith('flags') && !w.includes('quote not')).length}/${FIELD_NAMES.length} fields, ${(r.ms / 1000).toFixed(1)} s`)
  if (wrong.length) misses.push(`- **${file}**`, ...wrong.map((w) => `  - ${w}`))
}

const total = set.length * FIELD_NAMES.length
const right = Object.values(perField).reduce((a, b) => a + b, 0)
const sorted = [...times].sort((a, b) => a - b)
const pct = (n: number, d: number) => `${n}/${d} (${Math.round((100 * n) / d)}%)`
const lines = [
  `# Results: ${setName}`,
  '',
  `${set.length} contracts, ${FIELD_NAMES.length} terms each. Model: ${MODELS.chatModel}, temperature 0. Run ${new Date().toISOString().slice(0, 10)}.`,
  '',
  `- **Terms right:** ${pct(right, total)}`,
  `- **Contracts with exactly the right checklist flags:** ${pct(flagsRight, set.length)}`,
  `- **Quotes found word for word in the contract and about the right term:** ${pct(quotedFound, quoted)}`,
  `- **Time per contract:** median ${(sorted[Math.floor(sorted.length / 2)] / 1000).toFixed(1)} s, slowest ${(sorted.at(-1)! / 1000).toFixed(1)} s`,
  '',
  '| Term | Right |',
  '| --- | --- |',
  ...FIELD_NAMES.map((n) => `| ${n} | ${perField[n]}/${set.length} |`),
  '',
  '## Misses',
  '',
  ...(misses.length ? misses : ['None.']),
  '',
]
writeFileSync(join(root, 'eval', `results-${setName}.md`), lines.join('\n'))
console.log(lines.slice(4, 8).join('\n'))
