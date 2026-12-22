/**
 * Stop order for one driver's day: nearest neighbour to start, then 2-opt and Or-opt moves until none shortens
 * the route, from several starting orders. The route starts at the depot (or the last stop reached) and ends back at the depot. Distances are straight
 * lines on the demo's flat map, in kilometres; a real app would ask a routing engine for road distances.
 */

export interface Point {
  x: number
  y: number
}

export const distance = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y)

/** Length of start → points in `order` → end. */
export function routeLength(start: Point, end: Point, points: Point[], order: number[]): number {
  let total = 0
  let at = start
  for (const i of order) {
    total += distance(at, points[i])
    at = points[i]
  }
  return total + distance(at, end)
}

export function nearestNeighbour(start: Point, points: Point[], indices: number[] = points.map((_, i) => i)): number[] {
  const left = new Set(indices)
  const order: number[] = []
  let at = start
  while (left.size) {
    let best = -1
    for (const i of left) if (best < 0 || distance(at, points[i]) < distance(at, points[best])) best = i
    order.push(best)
    left.delete(best)
    at = points[best]
  }
  return order
}

/** Reverses sections of the route while that makes it shorter. The start and end stay fixed. */
export function twoOpt(start: Point, end: Point, points: Point[], order: number[]): number[] {
  const route = [...order]
  const at = (k: number) => (k < 0 ? start : k >= route.length ? end : points[route[k]])
  let improved = true
  while (improved) {
    improved = false
    for (let i = 0; i < route.length - 1; i++) {
      for (let k = i + 1; k < route.length; k++) {
        const before = distance(at(i - 1), at(i)) + distance(at(k), at(k + 1))
        const after = distance(at(i - 1), at(k)) + distance(at(i), at(k + 1))
        if (after < before - 1e-9) {
          route.splice(i, k - i + 1, ...route.slice(i, k + 1).reverse())
          improved = true
        }
      }
    }
  }
  return route
}

/** Moves runs of 1 to 3 consecutive stops, either way round, to wherever they shorten the route. */
export function orOpt(start: Point, end: Point, points: Point[], order: number[]): number[] {
  let route = [...order]
  let best = routeLength(start, end, points, route)
  let improved = true
  while (improved) {
    improved = false
    for (let size = 1; size <= 3 && !improved; size++) {
      for (let i = 0; i + size <= route.length && !improved; i++) {
        const run = route.slice(i, i + size)
        const rest = [...route.slice(0, i), ...route.slice(i + size)]
        for (let j = 0; j <= rest.length && !improved; j++) {
          if (j === i) continue
          for (const piece of [run, [...run].reverse()]) {
            const candidate = [...rest.slice(0, j), ...piece, ...rest.slice(j)]
            const length = routeLength(start, end, points, candidate)
            if (length < best - 1e-9) {
              route = candidate
              best = length
              improved = true
              break
            }
          }
        }
      }
    }
  }
  return route
}

function improve(start: Point, end: Point, points: Point[], route: number[]): number[] {
  for (;;) {
    const before = routeLength(start, end, points, route)
    route = orOpt(start, end, points, twoOpt(start, end, points, route))
    if (routeLength(start, end, points, route) >= before - 1e-9) return route
  }
}

/**
 * Local improvement can stop at a route that no single move shortens but is not the best, so the planner starts
 * from several orders: nearest neighbour from the start, from the end backwards, and with each of the 8 stops
 * nearest the start forced first. It keeps the shortest result.
 */
export function plan(start: Point, end: Point, points: Point[], indices: number[] = points.map((_, i) => i)): number[] {
  const starts = [nearestNeighbour(start, points, indices), nearestNeighbour(end, points, indices).reverse()]
  const firsts = [...indices].sort((a, b) => distance(start, points[a]) - distance(start, points[b])).slice(0, 8)
  for (const first of firsts) starts.push([first, ...nearestNeighbour(points[first], points, indices.filter((i) => i !== first))])
  let best: number[] = []
  let bestLength = Infinity
  for (const order of starts) {
    const route = improve(start, end, points, order)
    const length = routeLength(start, end, points, route)
    if (length < bestLength - 1e-9) [best, bestLength] = [route, length]
  }
  return best
}

/** The shortest order by trying every one. Only for checking `plan` on small days: 9 stops is 362,880 orders. */
export function bruteForce(start: Point, end: Point, points: Point[]): number[] {
  if (points.length > 9) throw new Error('too many stops to try every order')
  let best: number[] = []
  let bestLength = Infinity
  const walk = (order: number[], left: number[]) => {
    if (!left.length) {
      const length = routeLength(start, end, points, order)
      if (length < bestLength) [best, bestLength] = [order, length]
      return
    }
    for (const i of left) walk([...order, i], left.filter((j) => j !== i))
  }
  walk([], points.map((_, i) => i))
  return best
}
