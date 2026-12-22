import assert from 'node:assert/strict'
import { test } from 'node:test'
import { ask, buildMessages, citedNumbers, isRefusal, languageOf, normaliseCitations } from '../src/answer.ts'
import type { SearchIndex } from '../src/store.ts'
import { cosine, topK } from '../src/vector.ts'

const index: SearchIndex = {
  embedModel: 'fake',
  createdAt: '2026-12-23',
  chunks: [
    { id: 'a#0', doc: 'a', title: 'Nghỉ phép', heading: 'Phép năm', text: '14 ngày.', vector: [1, 0, 0] },
    { id: 'b#0', doc: 'b', title: 'Mua sắm', heading: 'Ngưỡng', text: 'Trên 50 triệu: Tổng giám đốc.', vector: [0, 1, 0] },
    { id: 'c#0', doc: 'c', title: 'Đào tạo', heading: 'Ngân sách', text: '6 triệu.', vector: [0.7, 0.7, 0] },
  ],
}

test('cosine similarity and top-k order', () => {
  assert.equal(cosine([1, 0], [1, 0]), 1)
  assert.equal(cosine([1, 0], [0, 1]), 0)
  assert.deepEqual(topK([1, 0, 0], index.chunks, 2).map((c) => c.doc), ['a', 'c'])
})

test('citations: brackets, lists, and "(n)" rewritten only for real sources', () => {
  assert.deepEqual(citedNumbers('A [2]. B [1, 3]. C [2]'), [1, 2, 3])
  assert.equal(normaliseCitations('Yes (1). Item (7).', 4), 'Yes [1]. Item (7).')
})

test('a refusal is only the refusal sentence', () => {
  assert.equal(isRefusal('Tài liệu không đề cập.'), true)
  assert.equal(isRefusal('The documents do not mention this.'), true)
  assert.equal(isRefusal('Giám đốc tài chính duyệt [1]. Tài liệu không đề cập đến trường hợp khác.'), false)
})

test('question language decides the answer language', () => {
  assert.equal(languageOf('Ai duyệt đơn mua?'), 'vi')
  assert.equal(languageOf('Who approves purchases?'), 'en')
  const [, user] = buildMessages('Who approves purchases?', [{ n: 1, doc: 'b', title: 'T', heading: 'H', text: 'X', score: 1 }])
  assert.match(user.content, /\[1\] T – H: X/)
  assert.match(user.content, /Answer in English\.$/)
})

test('ask: retrieves, answers, and keeps only the cited sources', async () => {
  const result = await ask('phép năm?', {
    index,
    k: 2,
    embed: async () => [[1, 0, 0]],
    chat: async (messages) => {
      assert.match(messages[1].content, /\[1\] Nghỉ phép – Phép năm: 14 ngày\./)
      return '14 ngày (1).'
    },
  })
  assert.equal(result.answer, '14 ngày [1].')
  assert.deepEqual(result.citations.map((c) => c.doc), ['a'])
  assert.deepEqual(result.retrieved.map((c) => c.n), [1, 2])
  assert.equal(result.refused, false)
  assert.ok(!('vector' in result.retrieved[0]))
})

test('ask: a refusal cites nothing', async () => {
  const result = await ask('gửi xe?', { index, embed: async () => [[0, 0, 1]], chat: async () => 'Tài liệu không đề cập.' })
  assert.equal(result.refused, true)
  assert.deepEqual(result.citations, [])
})
