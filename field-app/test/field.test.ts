import assert from 'node:assert/strict'
import { test } from 'node:test'
import { JOBS, TEMPLATES, templateFor } from '../src/checklists.ts'
import { createHeadOffice } from '../src/headOffice.ts'
import { type Answers, problems, reading, resultOf, summary } from '../src/inspection.ts'
import { backoff, enqueue, flush, newId, type Submission } from '../src/outbox.ts'
import { fresh, load, save, type Storage } from '../src/store.ts'

const fire = TEMPLATES.find((t) => t.id === 'fire')!
const food = TEMPLATES.find((t) => t.id === 'food')!
const memory = (): Storage & { data: Map<string, string> } => {
  const data = new Map<string, string>()
  return { data, getItem: async (k) => data.get(k) ?? null, setItem: async (k, v) => void data.set(k, v) }
}
const submission = (n: number): Submission => ({ id: `s${n}`, jobId: `J-${n}`, finishedAt: '2026-12-23T08:00:00Z', payload: { n } })

test('every template and job is complete in both languages', () => {
  for (const t of TEMPLATES) {
    assert.ok(t.title.vi && t.title.en)
    for (const i of t.items) assert.ok(i.label.vi && i.label.en, i.id)
  }
  for (const j of JOBS) assert.ok(templateFor(j), j.id)
})

test('a reading passes only inside its range, and accepts a comma or a minus sign', () => {
  assert.equal(reading('3,5'), 3.5)
  assert.equal(reading('−20'), -20)
  assert.ok(Number.isNaN(reading('ba độ')))
  assert.equal(resultOf(food, 'fridge', { value: '4' }), 'pass')
  assert.equal(resultOf(food, 'fridge', { value: '7.5' }), 'fail')
  assert.equal(resultOf(food, 'freezer', { value: '-12' }), 'fail')
  assert.equal(resultOf(food, 'freezer', { result: 'na' }), 'na')
})

test('a checklist cannot be sent with an unanswered item, or a failed item without a note', () => {
  const answers: Answers = Object.fromEntries(fire.items.map((i) => [i.id, { result: 'pass' as const }]))
  assert.deepEqual(problems(fire, answers), [])
  answers.exits = { result: 'fail' }
  delete answers.log
  assert.deepEqual(problems(fire, answers), [
    { itemId: 'exits', why: 'note-needed' },
    { itemId: 'log', why: 'unanswered' },
  ])
  answers.exits.note = 'Thùng hàng chắn cửa thoát hiểm phía sau'
  answers.log = { result: 'na' }
  assert.deepEqual(problems(fire, answers), [])
  assert.deepEqual(summary(fire, answers), { total: 5, answered: 5, pass: 3, fail: 1, na: 1 })
  assert.deepEqual(problems(food, { fridge: { value: 'abc' } })[0], { itemId: 'fridge', why: 'not-a-number' })
})

test('offline, checklists wait in order with a growing delay; back online, they go oldest first', async () => {
  const office = createHeadOffice()
  office.online = false
  let outbox = enqueue(enqueue(enqueue([], submission(1)), submission(2)), submission(3))
  let result = await flush(outbox, office.send, 0)
  assert.equal(result.sent.length, 0)
  assert.equal(result.outbox[0].attempts, 1)
  assert.equal(result.outbox[0].nextTryAt, 5_000)
  assert.equal((await flush(result.outbox, office.send, 1_000)).outbox[0].attempts, 1, 'not retried before its time')
  result = await flush(result.outbox, office.send, 5_000)
  assert.equal(result.outbox[0].nextTryAt, 5_000 + 10_000)
  office.online = true
  result = await flush(result.outbox, office.send, 15_000)
  assert.deepEqual(result.sent.map((s) => s.id), ['s1', 's2', 's3'])
  assert.equal(result.outbox.length, 0)
  assert.equal(backoff(10), 300_000)
  outbox = enqueue(outbox, submission(1))
  assert.equal(outbox.length, 3, 'the same submission is queued once')
})

test('a reply lost after the server stored the checklist does not create a second record on retry', async () => {
  const office = createHeadOffice(() => 0)
  office.loseReplies = 1
  let { outbox, sent } = await flush(enqueue([], submission(7)), office.send, 0)
  assert.equal(sent.length, 0)
  assert.equal(office.records.size, 1, 'stored although the reply was lost')
  office.loseReplies = 0
  ;({ outbox, sent } = await flush(outbox, office.send, 0, true))
  assert.equal(sent.length, 1)
  assert.equal(outbox.length, 0)
  assert.equal(office.records.size, 1)
})

test('a stuck checklist does not let later ones overtake it', async () => {
  const send = async (s: Submission) => {
    if (s.id === 's1') throw new Error('server error 500')
  }
  const { outbox, sent } = await flush(enqueue(enqueue([], submission(1)), submission(2)), send, 0)
  assert.deepEqual(sent, [])
  assert.deepEqual(outbox.map((e) => [e.id, e.attempts, e.lastError]), [['s1', 1, 'server error 500'], ['s2', 0, undefined]])
})

test('answers and the outbox survive a restart, and unreadable data starts fresh instead of crashing', async () => {
  const storage = memory()
  const state = fresh('en')
  state.answers['J-1041'] = { exits: { result: 'fail', note: 'Blocked by boxes' } }
  state.outbox = enqueue([], submission(1))
  await save(storage, state)
  assert.deepEqual(await load(storage), state)
  storage.data.set('field-app/state', '{not json')
  assert.deepEqual(await load(storage), fresh())
  assert.deepEqual(await load(memory()), fresh())
})

test('submission ids are 12 characters and differ', () => {
  const ids = new Set(Array.from({ length: 1000 }, () => newId()))
  assert.equal(ids.size, 1000)
  assert.match([...ids][0], /^[0-9a-z]{12}$/)
})
