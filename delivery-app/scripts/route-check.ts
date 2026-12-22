/**
 * How close the planner gets to the best possible order. For 5 to 9 stops, random days (seeded, so the numbers
 * repeat), it compares plan() with trying every order: round trips from the depot, and open routes from a stop
 * back to the depot, as when re-planning mid-day. Also reports the demo day's saving.
 * Run: npm run route-check
 */
import { dayLength } from '../src/delivery.ts'
import { bruteForce, plan, type Point, routeLength } from '../src/route.ts'
import { DEPOT, STOPS } from '../src/stops.ts'

function random(seed: number) {
  return () => {
    seed = (seed * 1_103_515_245 + 12_345) % 2 ** 31
    return seed / 2 ** 31
  }
}

for (const open of [false, true]) {
  console.log(open ? '\nOpen routes: from a stop, back to the depot' : 'Round trips from the depot')
  console.log('stops  days  optimal  average gap  worst gap  plan time  brute-force time')
  for (let n = 5; n <= 9; n++) {
    const rand = random(n * 7919 + (open ? 1 : 0))
    let optimal = 0
    let gapSum = 0
    let worst = 0
    let planMs = 0
    let bruteMs = 0
    const days = n === 9 ? 50 : 200
    for (let day = 0; day < days; day++) {
      const depot: Point = { x: rand() * 12, y: rand() * 9 }
      const from: Point = open ? { x: rand() * 12, y: rand() * 9 } : depot
      const points = Array.from({ length: n }, () => ({ x: rand() * 12, y: rand() * 9 }))
      let t = performance.now()
      const planned = routeLength(from, depot, points, plan(from, depot, points))
      planMs += performance.now() - t
      t = performance.now()
      const best = routeLength(from, depot, points, bruteForce(from, depot, points))
      bruteMs += performance.now() - t
      const gap = planned / best - 1
      if (gap < 1e-9) optimal++
      gapSum += gap
      worst = Math.max(worst, gap)
    }
    const pct = (x: number) => `${(x * 100).toFixed(2)}%`
    console.log(
      `${String(n).padStart(5)}  ${String(days).padStart(4)}  ${`${optimal}/${days}`.padStart(7)}  ${pct(gapSum / days).padStart(11)}  ${pct(worst).padStart(9)}  ${`${(planMs / days).toFixed(3)} ms`.padStart(9)}  ${`${(bruteMs / days).toFixed(1)} ms`.padStart(16)}`,
    )
  }
}

const asReceived = dayLength(STOPS, STOPS.map((s) => s.id), DEPOT)
let t = performance.now()
const order = plan(DEPOT, DEPOT, STOPS)
const ms = performance.now() - t
const planned = dayLength(STOPS, order.map((i) => STOPS[i].id), DEPOT)
console.log(`\nDemo day, ${STOPS.length} stops: in the order received ${asReceived.toFixed(1)} km, planned ${planned.toFixed(1)} km, ${Math.round((1 - planned / asReceived) * 100)}% shorter, planned in ${ms.toFixed(1)} ms.`)
t = performance.now()
const rand = random(99)
const big = Array.from({ length: 40 }, () => ({ x: rand() * 12, y: rand() * 9 }))
plan(DEPOT, DEPOT, big)
console.log(`40 random stops planned in ${(performance.now() - t).toFixed(0)} ms.`)
