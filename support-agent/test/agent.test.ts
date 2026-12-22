import assert from 'node:assert/strict'
import { test } from 'node:test'
import { languageOf, MAX_TOOL_ROUNDS, newConversation, respond } from '../src/agent.ts'
import type { Chat, Message } from '../src/ollama.ts'
import { Store } from '../src/store.ts'
import { matchItems, runTool } from '../src/tools.ts'

const TODAY = '2026-12-23'
const fresh = () => ({ store: new Store(':memory:', TODAY), session: newConversation('test') })

test('an order is shown only with the right last four phone digits, and a wrong guess reveals nothing', () => {
  const { store, session } = fresh()
  const wrong = runTool('lookup_order', { order_code: 'DH1002', phone_last4: '0000' }, store, session)
  assert.equal(wrong.step.ok, false)
  assert.doesNotMatch(wrong.content, /Nồi chiên|1290000/)
  const unknown = runTool('lookup_order', { order_code: 'DH9999', phone_last4: '0000' }, store, session)
  assert.equal(unknown.content, wrong.content)
  const noDigits = runTool('lookup_order', { order_code: 'DH1002' }, store, session)
  assert.match(noDigits.content, /phone_digits_needed/)
  const right = runTool('lookup_order', { order_code: 'dh1002', phone_last4: '5678' }, store, session)
  assert.equal(right.step.ok, true)
  assert.match(right.content, /Nồi chiên/)
})

test('once verified, the same order needs no digits again in that conversation, but another order does', () => {
  const { store, session } = fresh()
  runTool('lookup_order', { order_code: 'DH1002', phone_last4: '5678' }, store, session)
  assert.equal(runTool('lookup_order', { order_code: 'DH1002' }, store, session).step.ok, true)
  assert.equal(runTool('lookup_order', { order_code: 'DH1003' }, store, session).step.ok, false)
  const other = newConversation('someone-else')
  assert.equal(runTool('lookup_order', { order_code: 'DH1002' }, store, other).step.ok, false)
})

test('a refund request computes its own amount and waits for staff, whatever the model passes', () => {
  const { store, session } = fresh()
  const r = runTool(
    'request_refund',
    { order_code: 'DH1002', phone_last4: '5678', items: ['cái chảo'], amount: 5_000_000, status: 'approved' },
    store,
    session,
  )
  assert.equal(r.step.ok, true)
  assert.equal(r.step.amount, 350_000)
  const [refund] = store.refunds('DH1002')
  assert.equal(refund.status, 'pending')
  assert.deepEqual(refund.lines, [2])
})

test('refund rules: return period, duplicates, not delivered, and an unclear item', () => {
  const { store, session } = fresh()
  assert.match(runTool('request_refund', { order_code: 'DH1003', phone_last4: '9012' }, store, session).content, /return_window_passed/)
  assert.match(runTool('request_refund', { order_code: 'DH1005', phone_last4: '7890' }, store, session).content, /already_requested/)
  assert.match(runTool('request_refund', { order_code: 'DH1001', phone_last4: '1234' }, store, session).content, /not_delivered/)
  const unclear = runTool('request_refund', { order_code: 'DH1002', phone_last4: '5678', items: ['television'] }, store, session)
  assert.match(unclear.content, /lines_required/)
  assert.equal(store.refunds('DH1002').length, 0)
})

test('matches item names written without accents or in English', () => {
  const { store } = fresh()
  const order = store.order('DH1002')!
  assert.deepEqual(matchItems(order, ['noi chien']), [1])
  assert.deepEqual(matchItems(order, ['Chảo']), [2])
  assert.deepEqual(matchItems(order, ['the air fryer']), [1])
  assert.deepEqual(matchItems(order, ['tivi']), [])
})

test('only orders not yet shipped can be cancelled', () => {
  const { store, session } = fresh()
  assert.equal(runTool('cancel_order', { order_code: 'DH1001', phone_last4: '1234' }, store, session).step.outcome, 'cannot_cancel')
  assert.equal(runTool('cancel_order', { order_code: 'DH1004', phone_last4: '3456' }, store, session).step.outcome, 'cancelled')
  assert.equal(store.order('DH1004')!.status, 'cancelled')
})

test('only staff can approve, and only once', () => {
  const { store, session } = fresh()
  runTool('request_refund', { order_code: 'DH1002', phone_last4: '5678', lines: [1] }, store, session)
  const id = store.refunds('DH1002')[0].id
  assert.equal(store.decideRefund(id, true).ok, true)
  assert.equal(store.decideRefund(id, false).ok, false)
  assert.ok(store.audit().every((entry) => entry.tool !== 'decideRefund'))
})

test('the agent loop feeds tool results back and returns the final reply', async () => {
  const { store } = fresh()
  const seen: Message[][] = []
  const chat: Chat = async (messages) => {
    seen.push([...messages])
    if (seen.length === 1) {
      return { role: 'assistant', content: '', tool_calls: [{ function: { name: 'lookup_order', arguments: { order_code: 'DH1001', phone_last4: '1234' } } }] }
    }
    return { role: 'assistant', content: 'Đơn đang giao, dự kiến ngày mai.' }
  }
  const conversation = newConversation('loop')
  const turn = await respond(conversation, 'Đơn DH1001 đuôi 1234 đến đâu rồi?', { chat, store })
  assert.equal(turn.reply, 'Đơn đang giao, dự kiến ngày mai.')
  assert.deepEqual(
    turn.steps.map((s) => s.tool),
    ['lookup_order'],
  )
  assert.equal(seen[1].at(-1)!.role, 'tool')
  assert.match(seen[0][0].content, /reply in Vietnamese/)
  assert.deepEqual(
    conversation.history.map((m) => m.role),
    ['user', 'assistant'],
  )
})

test('a model that keeps calling tools is made to answer after the limit', async () => {
  const { store } = fresh()
  let calls = 0
  const chat: Chat = async (_messages, tools) => {
    calls++
    if (!tools.length) return { role: 'assistant', content: 'Xin lỗi, tôi chưa xử lý được.' }
    return { role: 'assistant', content: '', tool_calls: [{ function: { name: 'lookup_order', arguments: { order_code: 'DH1001' } } }] }
  }
  const turn = await respond(newConversation('stuck'), 'Đơn DH1001?', { chat, store })
  assert.equal(calls, MAX_TOOL_ROUNDS + 1)
  assert.equal(turn.steps.length, MAX_TOOL_ROUNDS)
  assert.equal(turn.reply, 'Xin lỗi, tôi chưa xử lý được.')
})

test('detects the customer language, including Vietnamese typed without accents', () => {
  assert.equal(languageOf('Đơn DH1001 đến đâu rồi?'), 'vi')
  assert.equal(languageOf('huy don DH1004 giup minh'), 'vi')
  assert.equal(languageOf('This is ridiculous. I want to speak to a manager.'), 'en')
  assert.equal(languageOf('Where is my order DH1001?'), 'en')
})
