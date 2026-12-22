import assert from 'node:assert/strict'
import { mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { PRODUCTS, productText } from '../src/catalog.ts'
import { fuse } from '../src/fuse.ts'
import { keywordIndex } from '../src/keyword.ts'
import { plainSearch } from '../src/plain.ts'
import { createSearch } from '../src/search.ts'
import { loadVectors, type Vectors } from '../src/semantic.ts'
import { fold, hasMarks, words } from '../src/text.ts'

// A stand-in for the embedding model: a bag of unaccented words hashed into 64 numbers.
const fakeEmbed = async (texts: string[]) =>
  texts.map((text) => {
    const vector = new Array(64).fill(0)
    for (const word of words(fold(text))) vector[[...word].reduce((h, c) => (h * 31 + c.charCodeAt(0)) % 64, 7)] += 1
    return vector
  })
const fakeVectors = async (): Promise<Vectors> => {
  const vectors = await fakeEmbed(PRODUCTS.map(productText))
  return { model: 'fake', items: PRODUCTS.map((p, i) => ({ id: p.id, vector: vectors[i], folded: vectors[i] })) }
}

test('fold drops accents and tone marks, including đ and both tone placements', () => {
  assert.equal(fold('Nồi chiên không dầu'), 'noi chien khong dau')
  assert.equal(fold('Đèn ĐIỆN'), 'den dien')
  assert.equal(fold('sức khoẻ'), fold('sức khỏe'))
  assert.equal(hasMarks('noi'), false)
  assert.equal(hasMarks('nồi'), true)
})

test('words treats text pasted in decomposed Unicode the same as typed text', () => {
  assert.deepEqual(words('Máy hút bụi'.normalize('NFD')), words('Máy hút bụi'))
  assert.deepEqual(words('Sạc 10.000 mAh, USB-C'), ['sạc', '10', '000', 'mah', 'usb', 'c'])
})

test('the plain baseline misses a query typed without accents', () => {
  assert.deepEqual(plainSearch(PRODUCTS, 'nồi chiên', 5), ['noi-chien-5l', 'noi-chien-3l'])
  assert.deepEqual(plainSearch(PRODUCTS, 'noi chien', 5), [])
})

test('keyword search finds products typed without accents, with typos and unfinished words', () => {
  const search = keywordIndex(PRODUCTS)
  const top = (q: string) => search(q, 5).map((r) => r.id)
  assert.ok(top('noi chien khong dau').slice(0, 2).every((id) => id.startsWith('noi-chien')))
  assert.ok(top('tai ngee bluetooth').includes('tai-nghe-the-thao'))
  assert.equal(top('may do huyet ap')[0], 'may-do-huyet-ap')
  assert.deepEqual(top('sac du pho').slice(0, 2).sort(), ['sac-du-phong-10k', 'sac-du-phong-20k'])
})

test('fusion ranks a product found by both methods above one found first by only one', () => {
  const fused = fuse({ keyword: ['a', 'b'], semantic: ['c', 'b'] })
  assert.equal(fused[0].id, 'b')
  assert.deepEqual(fused[0].via, ['keyword', 'semantic'])
  assert.equal(fused.length, 3)
})

test('hybrid search marks how each product was found', async () => {
  const search = createSearch({ products: PRODUCTS, vectors: await fakeVectors(), embed: fakeEmbed })
  const r = await search('noi chien khong dau')
  assert.equal(r.hybrid.semantic, true)
  assert.ok(r.hybrid.hits[0].id.startsWith('noi-chien'))
  assert.deepEqual(r.hybrid.hits[0].via, ['keyword', 'semantic'])
  assert.equal(r.plain.hits.length, 0)
})

test('falls back to keywords when the model is down or the index is missing', async () => {
  const down = createSearch({
    products: PRODUCTS,
    vectors: await fakeVectors(),
    embed: async () => {
      throw new Error('Cannot reach Ollama')
    },
  })
  const r = await down('may hut bui')
  assert.equal(r.hybrid.semantic, false)
  assert.equal(r.hybrid.reason, 'Cannot reach Ollama')
  assert.deepEqual(
    r.hybrid.hits.map((h) => h.id),
    r.keyword.hits.map((h) => h.id),
  )
  const noIndex = await createSearch({ products: PRODUCTS, vectors: null, embed: fakeEmbed })('may hut bui')
  assert.match(noIndex.hybrid.reason ?? '', /npm run index/)
})

test('embeds a repeated query once', async () => {
  let calls = 0
  const search = createSearch({
    products: PRODUCTS,
    vectors: await fakeVectors(),
    embed: (texts) => {
      calls++
      return fakeEmbed(texts)
    },
  })
  await search('Quạt điều hoà')
  await search(' quạt điều hoà ')
  assert.equal(calls, 1)
})

test('refuses an index built with another model or before unaccented vectors', () => {
  const dir = mkdtempSync(join(tmpdir(), 'product-search-'))
  const file = join(dir, 'vectors.json')
  writeFileSync(file, JSON.stringify({ model: 'other', items: [{ id: 'x', vector: [1], folded: [1] }] }))
  assert.throws(() => loadVectors(file, 'bge-m3'), /npm run index/)
  writeFileSync(file, JSON.stringify({ model: 'bge-m3', items: [{ id: 'x', vector: [1] }] }))
  assert.throws(() => loadVectors(file, 'bge-m3'), /npm run index/)
  assert.equal(loadVectors(join(dir, 'missing.json'), 'bge-m3'), null)
})

test('every product id is unique and every query in both sets expects a real product', async () => {
  const ids = new Set(PRODUCTS.map((p) => p.id))
  assert.equal(ids.size, PRODUCTS.length)
  for (const set of ['queries', 'holdout']) {
    const { default: cases } = await import(`../eval/${set}.json`, { with: { type: 'json' } })
    for (const c of cases as { expect: string[] }[]) for (const id of c.expect) assert.ok(ids.has(id), id)
  }
})
