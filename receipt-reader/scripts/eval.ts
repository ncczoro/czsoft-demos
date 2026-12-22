/**
 * Reads every receipt in a set with the local model and compares each reading with the true values.
 *   node scripts/eval.ts            tuning set  → eval/results-receipts.md, eval/answers-receipts.json
 *   node scripts/eval.ts holdout    held-out set → eval/results-holdout.md, eval/answers-holdout.json
 * Run the held-out set once, after tuning is finished. A third argument renames the output, e.g. "holdout-rerun".
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import type { Truth } from './make-receipts.ts'
import { MODELS, ollamaGenerate } from '../src/ollama.ts'
import { type ReadResult, read } from '../src/receipt.ts'
import { FIELDS, type Score, score } from '../src/score.ts'

const root = join(import.meta.dirname, '..')
const set = process.argv[2] === 'holdout' ? 'holdout' : 'receipts'
const name = process.argv[3] ?? set
/** The day the evaluation counts as "today" for the date check. All receipts are dated before it. */
const TODAY = '2026-12-23'

const truths = JSON.parse(readFileSync(join(root, 'eval', `${set}.json`), 'utf8')) as Truth[]
const generate = ollamaGenerate()
const rows: { truth: Truth; result: ReadResult; score: Score }[] = []

for (const truth of truths) {
  const image = readFileSync(join(root, truth.file)).toString('base64')
  const result = await read(image, generate, TODAY)
  const s = score(truth, result.receipt)
  rows.push({ truth, result, score: s })
  const failed = result.checks.filter((c) => !c.ok).map((c) => c.code + (c.line ? c.line : ''))
  console.log(
    `${truth.id} ${truth.layout.padEnd(10)} fields ${FIELDS.filter((f) => s.fields[f]).length}/10 lines ${s.linesRight}/${s.lines} ` +
      `numbers ${s.numbersRight ? 'right' : 'WRONG'} ${result.ok ? 'passes checks' : `FLAGGED ${failed.join(',')}`} ${(result.ms / 1000).toFixed(1)}s`,
  )
  for (const miss of s.misses) console.log(`    ${miss}`)
}

const n = rows.length
const count = (f: (r: (typeof rows)[number]) => boolean) => rows.filter(f).length
const median = (xs: number[]) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)]
const modelWrong = rows.filter((r) => !r.score.numbersRight)
const clean = rows.filter((r) => r.score.numbersRight && !r.truth.printedError)
const printed = rows.filter((r) => r.truth.printedError)
const lines = rows.reduce((s, r) => s + r.score.lines, 0)

const md = [
  `# Receipt reading: ${set === 'holdout' ? 'held-out set' : 'tuning set'}`,
  '',
  `Model ${MODELS.visionModel} through Ollama, temperature 0. ${n} synthetic receipt photos. "Today" for the date check: ${TODAY}.`,
  '',
  '| Measure | Result |',
  '| --- | --- |',
  `| Fields right (10 per receipt) | ${rows.reduce((s, r) => s + FIELDS.filter((f) => r.score.fields[f]).length, 0)}/${n * 10} |`,
  `| Item lines fully right (name, quantity, unit price, amount) | ${rows.reduce((s, r) => s + r.score.linesRight, 0)}/${lines} |`,
  `| Item lines with the numbers right | ${rows.reduce((s, r) => s + r.score.lineNumbersRight, 0)}/${lines} |`,
  `| Names with every accent right (shop and lines) | ${rows.reduce((s, r) => s + r.score.namesExact, 0)}/${rows.reduce((s, r) => s + r.score.names, 0)} |`,
  `| Total right | ${count((r) => r.score.fields.total)}/${n} |`,
  `| Receipts with every number right | ${count((r) => r.score.numbersRight)}/${n} |`,
  `| Receipts with everything right | ${count((r) => r.score.allRight)}/${n} |`,
  `| Readings with a wrong number that the checks flagged | ${modelWrong.filter((r) => !r.result.ok).length}/${modelWrong.length} |`,
  `| Correct readings of correct receipts that were flagged (false alarms) | ${clean.filter((r) => !r.result.ok).length}/${clean.length} |`,
  `| Receipts with a printed arithmetic mistake that were flagged | ${printed.filter((r) => !r.result.ok).length}/${printed.length} |`,
  `| Median time per receipt | ${(median(rows.map((r) => r.result.ms)) / 1000).toFixed(1)} s |`,
  '',
  '## By field',
  '',
  '| Field | Right |',
  '| --- | --- |',
  ...FIELDS.map((f) => `| ${f} | ${count((r) => r.score.fields[f])}/${n} |`),
  '',
  '## By receipt',
  '',
  '| Receipt | Layout | Photo | Fields | Lines | Numbers | Checks | Time |',
  '| --- | --- | --- | --- | --- | --- | --- | --- |',
  ...rows.map(({ truth, result, score: s }) => {
    const failed = result.checks.filter((c) => !c.ok).map((c) => c.code + (c.line ? ` ${c.line}` : ''))
    return `| ${truth.id}${truth.printedError ? ` (printed ${truth.printedError} mistake)` : ''} | ${truth.layout} | ${truth.photo.join(', ')} | ${FIELDS.filter((f) => s.fields[f]).length}/10 | ${s.linesRight}/${s.lines} | ${s.numbersRight ? 'right' : 'wrong'} | ${result.ok ? 'pass' : `flagged: ${failed.join(', ')}`} | ${(result.ms / 1000).toFixed(1)} s |`
  }),
  '',
  '## What was wrong',
  '',
  ...rows.flatMap(({ truth, score: s }) => (s.misses.length ? [`- **${truth.id}**: ${s.misses.join('; ')}`] : [])),
  '',
]
writeFileSync(join(root, 'eval', `results-${name}.md`), md.join('\n'))
writeFileSync(
  join(root, 'eval', `answers-${name}.json`),
  JSON.stringify(
    rows.map((r) => ({ id: r.truth.id, ...r.result })),
    null,
    2,
  ) + '\n',
)
console.log(md.slice(4, 17).join('\n'))
