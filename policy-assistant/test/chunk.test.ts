import assert from 'node:assert/strict'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { chunkMarkdown, embeddingText } from '../src/chunk.ts'
import { loadIndex, readHandbook, saveIndex } from '../src/store.ts'

test('one chunk per ## section, with the page title, comments removed', () => {
  const chunks = chunkMarkdown('02-x.md', '# Nghỉ phép\n\n<!-- note -->\n\n## Nghỉ phép năm\n\n14 ngày.\nThêm 1 ngày.\n\n## Nghỉ ốm\n\nBáo trước 9:00.\n')
  assert.deepEqual(chunks, [
    { id: '02-x#0', doc: '02-x', title: 'Nghỉ phép', heading: 'Nghỉ phép năm', text: '14 ngày. Thêm 1 ngày.' },
    { id: '02-x#1', doc: '02-x', title: 'Nghỉ phép', heading: 'Nghỉ ốm', text: 'Báo trước 9:00.' },
  ])
  assert.equal(embeddingText(chunks[1]), 'Nghỉ phép – Nghỉ ốm: Báo trước 9:00.')
})

test('the handbook splits into 28 sections across 8 pages, none empty', () => {
  const chunks = readHandbook(join(import.meta.dirname, '..', 'handbook'))
  assert.equal(chunks.length, 28)
  assert.equal(new Set(chunks.map((c) => c.doc)).size, 8)
  assert.ok(chunks.every((c) => c.text.length > 20 && !c.text.includes('<!--')))
})

test('an index loads only with the embedding model that built it', () => {
  const dir = mkdtempSync(join(tmpdir(), 'policy-index-'))
  const path = join(dir, 'index.json')
  saveIndex(path, { embedModel: 'bge-m3', createdAt: '2026-01-01T00:00:00Z', chunks: [] })
  assert.equal(loadIndex(path, 'bge-m3').embedModel, 'bge-m3')
  assert.throws(() => loadIndex(path, 'other-model'), /built with bge-m3, not other-model/)
  assert.throws(() => loadIndex(join(dir, 'missing.json'), 'bge-m3'), /npm run index/)
  rmSync(dir, { recursive: true })
})
