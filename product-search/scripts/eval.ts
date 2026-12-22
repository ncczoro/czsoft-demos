/**
 * Scores every query in a set with four methods: plain substring, keyword, meaning only, and both fused.
 * A query counts as found when a product it expects is in the top 5; "first" when one is ranked first.
 * Writes eval/results-<set>.md. Run: npm run eval [-- eval/holdout.json] (needs Ollama and the index).
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { PRODUCTS } from '../src/catalog.ts'
import { embed, MODELS } from '../src/ollama.ts'
import { createSearch } from '../src/search.ts'
import { loadVectors, nearest } from '../src/semantic.ts'

interface Case {
  kind: string
  q: string
  expect: string[]
}

const KINDS: Record<string, string> = {
  exact: 'Typed with accents',
  'no-accent': 'Without accents',
  typo: 'With a typo',
  short: 'Short forms (ko, k, dt)',
  dialect: 'Regional or other words',
  describe: 'Describes a need',
  english: 'In English',
}
const METHODS = ['plain', 'keyword', 'semantic', 'hybrid'] as const
type Method = (typeof METHODS)[number]
const LABELS: Record<Method, string> = {
  plain: 'Name contains the query',
  keyword: 'Keyword (no accents, typos)',
  semantic: 'Meaning only (bge-m3)',
  hybrid: 'Keyword + meaning',
}

const root = join(import.meta.dirname, '..')
const setFile = process.argv[2] ?? join('eval', 'queries.json')
const setName = setFile.replace(/^.*\//, '').replace(/\.json$/, '')
const cases: Case[] = JSON.parse(readFileSync(join(root, setFile), 'utf8'))
const known = new Set(PRODUCTS.map((p) => p.id))
for (const c of cases) for (const id of c.expect) if (!known.has(id)) throw new Error(`Unknown product ${id} in "${c.q}"`)

const vectors = loadVectors(join(root, 'data', 'vectors.json'), MODELS.embedModel)
if (!vectors) throw new Error('Build the index first: npm run index')
const search = createSearch({ products: PRODUCTS, vectors, embed: (t) => embed(t) })
await embed(['khởi động']) // load the model before timing

const score = (ids: string[], expect: string[]) => ({
  found: ids.slice(0, 5).some((id) => expect.includes(id)),
  first: expect.includes(ids[0]),
})
const rows: { c: Case; ids: Record<Method, string[]> }[] = []
const keywordMs: number[] = []
const hybridMs: number[] = []
for (const c of cases) {
  const r = await search(c.q)
  if (!r.hybrid.semantic) throw new Error(r.hybrid.reason)
  const [vector] = await embed([c.q])
  rows.push({
    c,
    ids: {
      plain: r.plain.hits.map((h) => h.id),
      keyword: r.keyword.hits.map((h) => h.id),
      semantic: nearest(vectors, vector, 5).map((h) => h.id),
      hybrid: r.hybrid.hits.map((h) => h.id),
    },
  })
  keywordMs.push(r.keyword.ms)
  hybridMs.push(r.hybrid.ms)
}

const median = (xs: number[]) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)]
const pct = (n: number, total: number) => `${n}/${total} (${Math.round((100 * n) / total)}%)`
const count = (subset: typeof rows, m: Method, key: 'found' | 'first') =>
  subset.filter((row) => score(row.ids[m], row.c.expect)[key]).length

const lines = [
  `# Results: ${setName}`,
  '',
  `${cases.length} queries, ${PRODUCTS.length} products. Embedding model: ${MODELS.embedModel}. Run ${new Date().toISOString().slice(0, 10)}.`,
  '',
  'A query is **found** when a product it expects is in the top 5, and **first** when one is ranked first.',
  '',
  '| Method | Found in top 5 | Ranked first |',
  '| --- | --- | --- |',
  ...METHODS.map((m) => `| ${LABELS[m]} | ${pct(count(rows, m, 'found'), rows.length)} | ${pct(count(rows, m, 'first'), rows.length)} |`),
  '',
  '## Found in top 5, by kind of query',
  '',
  `| Kind | Queries | ${METHODS.map((m) => LABELS[m]).join(' | ')} |`,
  `| --- | --- | ${METHODS.map(() => '---').join(' | ')} |`,
  ...Object.entries(KINDS)
    .filter(([kind]) => rows.some((row) => row.c.kind === kind))
    .map(([kind, label]) => {
      const subset = rows.filter((row) => row.c.kind === kind)
      return `| ${label} | ${subset.length} | ${METHODS.map((m) => count(subset, m, 'found')).join(' | ')} |`
    }),
  '',
  `Median time per query on this machine: keyword ${median(keywordMs).toFixed(2)} ms; keyword + meaning ${median(hybridMs).toFixed(0)} ms (most of it is embedding the query).`,
  '',
  '## Misses of keyword + meaning',
  '',
  ...rows
    .filter((row) => !score(row.ids.hybrid, row.c.expect).found)
    .map((row) => `- "${row.c.q}" expected ${row.c.expect.join(', ')}; got ${row.ids.hybrid.join(', ')}`),
  '',
]
if (lines.at(-2) === '') lines.splice(-1, 0, 'None.')
writeFileSync(join(root, 'eval', `results-${setName}.md`), lines.join('\n'))
console.log(lines.slice(6, 13 + Object.keys(KINDS).length + 4).join('\n'))
