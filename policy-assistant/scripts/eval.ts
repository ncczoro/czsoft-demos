/**
 * Runs every question in eval/questions.json through the assistant and scores it:
 * - retrieval: the expected handbook page is among the sections given to the model;
 * - answer: the expected fact appears and at least one source is cited, or, for questions the handbook
 *   does not answer, the assistant says so.
 * Writes eval/results.md, or eval/results-<name>.md for another set. Run: npm run eval [-- eval/holdout.json]
 * (needs Ollama and the index).
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { cpus } from 'node:os'
import { join } from 'node:path'
import { ask } from '../src/answer.ts'
import { chat, embed, MODELS } from '../src/ollama.ts'
import { loadIndex } from '../src/store.ts'

interface Case {
  q: string
  doc?: string
  expect?: string
  refuse?: boolean
}

const root = join(import.meta.dirname, '..')
const setFile = process.argv[2] ?? join('eval', 'questions.json')
const setName = setFile.replace(/^.*\//, '').replace(/\.json$/, '')
const cases: Case[] = JSON.parse(readFileSync(join(root, setFile), 'utf8'))
const index = loadIndex(join(root, 'data', 'index.json'), MODELS.embedModel)
const deps = { index, embed: (t: string[]) => embed(t), chat: (m: Parameters<typeof chat>[0]) => chat(m) }

await ask('khởi động', deps) // load both models before timing
const rows: string[] = []
let retrievalHits = 0
let answerable = 0
let answersRight = 0
let refusalsRight = 0
let refusals = 0
const times: number[] = []

for (const c of cases) {
  const result = await ask(c.q, deps)
  times.push(result.ms)
  let pass: boolean
  let found = '–'
  if (c.refuse) {
    refusals++
    pass = result.refused
    if (pass) refusalsRight++
  } else {
    answerable++
    const hit = result.retrieved.some((s) => s.doc === c.doc)
    if (hit) retrievalHits++
    found = hit ? 'yes' : 'no'
    pass = !result.refused && new RegExp(c.expect!, 'i').test(result.answer) && result.citations.length > 0
    if (pass) answersRight++
  }
  rows.push(`| ${pass ? '✅' : '❌'} | ${c.q} | ${found} | ${result.answer.replace(/\s+/g, ' ').replace(/\|/g, '\\|')} | ${result.ms} |`)
  console.log(`${pass ? 'PASS' : 'FAIL'} ${result.ms} ms  ${c.q}\n     ${result.answer.replace(/\s+/g, ' ')}`)
}

const sorted = [...times].sort((a, b) => a - b)
const median = sorted[Math.floor(sorted.length / 2)]
const summary = [
  `- Retrieval: expected page among the ${4} sections shown to the model for **${retrievalHits} of ${answerable}** answerable questions`,
  `- Answers: correct fact with a cited source for **${answersRight} of ${answerable}**`,
  `- Out-of-scope: said the handbook does not cover it for **${refusalsRight} of ${refusals}**`,
  `- Time per question: median **${(median / 1000).toFixed(1)} s**, slowest ${(sorted.at(-1)! / 1000).toFixed(1)} s`,
]
const report = `# Evaluation results: ${setName}

Run on ${new Date().toISOString().slice(0, 10)} · ${MODELS.chatModel} and ${MODELS.embedModel} via Ollama · ${cpus()[0].model} · Node ${process.version}

${summary.join('\n')}

| | Question | Right page retrieved | Answer | ms |
| --- | --- | --- | --- | --- |
${rows.join('\n')}
`
writeFileSync(join(root, 'eval', setName === 'questions' ? 'results.md' : `results-${setName}.md`), report)
console.log('\n' + summary.join('\n'))
