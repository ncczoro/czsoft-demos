import assert from 'node:assert/strict'
import { test } from 'node:test'
import { cash, dayLength, ink, type Outcome, pending, position, proofProblems, remaining, replan, signaturePath } from '../src/delivery.ts'
import { createHeadOffice } from '../src/office.ts'
import { backoff, enqueue, type Entry, flush } from '../src/outbox.ts'
import { bruteForce, nearestNeighbour, plan, type Point, routeLength } from '../src/route.ts'
import { scribble, seed } from '../src/seed.ts'
import { load, save } from '../src/store.ts'
import { DEPOT, km, money, STOPS } from '../src/stops.ts'
import { STRINGS } from '../src/strings.ts'

function random(seed: number) {
  return () => {
    seed = (seed * 1_103_515_245 + 12_345) % 2 ** 31
    return seed / 2 ** 31
  }
}

const NOW = new Date('2026-12-23T03:41:00Z')

test('the planned order visits every stop once, and is never longer than nearest neighbour alone', () => {
  const rand = random(1)
  for (let day = 0; day < 100; day++) {
    const depot = { x: rand() * 12, y: rand() * 9 }
    const points = Array.from({ length: 12 }, () => ({ x: rand() * 12, y: rand() * 9 }))
    const order = plan(depot, depot, points)
    assert.deepEqual([...order].sort((a, b) => a - b), points.map((_, i) => i))
    assert.ok(routeLength(depot, depot, points, order) <= routeLength(depot, depot, points, nearestNeighbour(depot, points)) + 1e-9)
  }
})

test('on small days the plan is within 4% of the best possible order, and usually equal to it', () => {
  const rand = random(7)
  let optimal = 0
  for (let day = 0; day < 60; day++) {
    const start: Point = { x: rand() * 12, y: rand() * 9 }
    const end: Point = day % 2 ? start : { x: rand() * 12, y: rand() * 9 }
    const points = Array.from({ length: 7 }, () => ({ x: rand() * 12, y: rand() * 9 }))
    const planned = routeLength(start, end, points, plan(start, end, points))
    const best = routeLength(start, end, points, bruteForce(start, end, points))
    assert.ok(planned <= best * 1.04, `day ${day}: ${planned} vs ${best}`)
    if (planned < best + 1e-9) optimal++
  }
  assert.ok(optimal >= 55, `${optimal}/60 optimal`)
})

test('the demo day: planned is less than half the distance of the order received', () => {
  const planned = seed(NOW).order
  assert.equal(planned.length, STOPS.length)
  const asReceived = dayLength(STOPS, STOPS.map((s) => s.id), DEPOT)
  assert.ok(dayLength(STOPS, planned, DEPOT) < asReceived / 2)
})

test('proof of delivery needs a name, a real signature and, for cash on delivery, the cash', () => {
  const codStop = STOPS.find((s) => s.cod > 0)!
  const prepaid = STOPS.find((s) => s.cod === 0)!
  assert.deepEqual(proofProblems(codStop, { receivedBy: ' ', signature: [[[10, 10]]], cashConfirmed: false }), ['name', 'signature', 'cash'])
  assert.deepEqual(proofProblems(prepaid, { receivedBy: 'Mẫu A', signature: scribble(0), cashConfirmed: false }), [])
  assert.deepEqual(proofProblems(prepaid, { receivedBy: 'Mẫu A', signature: [[[0, 0], [20, 0]], [[0, 10], [20, 10]]], cashConfirmed: false }), ['signature'], 'two short scratches are not a signature')
  assert.ok(ink(scribble(1)) > 200)
  assert.equal(signaturePath([[[1, 2], [3, 4]], [[5, 6]]]), 'M1 2L3 4M5 6l0.1 0')
})

test('cash on delivery adds up: collected, back to the depot, and still out', () => {
  const state = seed(NOW)
  const totals = cash(STOPS, state.outcomes)
  assert.equal(totals.expected, STOPS.reduce((sum, s) => sum + s.cod, 0))
  assert.equal(totals.collected + totals.returned + totals.outstanding, totals.expected)
  const delivered = Object.entries(state.outcomes).filter(([, o]) => o.status === 'delivered').map(([id]) => STOPS.find((s) => s.id === id)!.cod)
  assert.equal(totals.collected, delivered.reduce((a, b) => a + b, 0))
})

test('after a failed stop, re-planning starts from there and keeps the finished stops first', () => {
  const state = seed(NOW)
  const done = state.order.filter((id) => state.outcomes[id])
  const order = replan(STOPS, state.outcomes, DEPOT)
  assert.deepEqual(order.slice(0, done.length), done)
  assert.deepEqual([...order].sort(), STOPS.map((s) => s.id).sort())
  assert.deepEqual(position(STOPS, state.outcomes, DEPOT), STOPS.find((s) => s.id === state.order[3]))
  assert.ok(remaining(STOPS, order, state.outcomes, DEPOT) <= remaining(STOPS, state.order, state.outcomes, DEPOT) + 1e-9)
  assert.equal(pending(order, state.outcomes).length, STOPS.length - 4)
})

test('results recorded offline wait in order, and a lost reply is not stored twice', async () => {
  const office = createHeadOffice(() => 0)
  office.online = false
  let outbox: Entry[] = []
  outbox = enqueue(outbox, { id: 'a', jobId: 'L-2301', finishedAt: NOW.toISOString(), payload: {} })
  outbox = enqueue(outbox, { id: 'b', jobId: 'L-2302', finishedAt: NOW.toISOString(), payload: {} })
  let result = await flush(outbox, office.send, 0)
  assert.equal(result.outbox[0].attempts, 1)
  assert.equal(result.outbox[0].nextTryAt, backoff(1))
  office.online = true
  office.loseReplies = 1
  result = await flush(result.outbox, office.send, 10_000)
  assert.equal(office.records.size, 1)
  office.loseReplies = 0
  result = await flush(result.outbox, office.send, 60_000)
  assert.deepEqual(result.sent.map((s) => s.jobId), ['L-2301', 'L-2302'])
  assert.equal(office.records.size, 2)
})

test('state survives a restart; text, money and distance in both languages', async () => {
  const map = new Map<string, string>()
  const storage = { getItem: async (k: string) => map.get(k) ?? null, setItem: async (k: string, v: string) => void map.set(k, v) }
  assert.equal(await load(storage), null)
  const state = seed(NOW, 'en')
  const failed: Outcome = { status: 'failed', at: NOW.toISOString(), reason: 'wrong-address', note: '' }
  state.outcomes['L-2310'] = failed
  await save(storage, state)
  assert.deepEqual(await load(storage), state)
  map.set('delivery-app/state', '[]')
  assert.equal(await load(storage), null)
  assert.deepEqual(Object.keys(STRINGS.vi).sort(), Object.keys(STRINGS.en).sort())
  assert.equal(money(1_200_000, 'vi'), '1.200.000 ₫')
  assert.equal(km(30.64, 'vi'), '30,6 km')
  assert.equal(km(30.64, 'en'), '30.6 km')
})
