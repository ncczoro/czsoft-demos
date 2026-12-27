import { Rng } from '../../engine/rng.ts'

/** Each tube holds four units, listed from the bottom up. */
export const SIZE = 4
export type Tubes = number[][]

export const colours = (level: number): number => Math.min(3 + Math.floor(level / 2), 8)

const full = (tube: readonly number[]) => tube.length === SIZE && tube.every((c) => c === tube[0])
export const solved = (tubes: Tubes): boolean => tubes.every((tube) => !tube.length || full(tube))

/** How many units would flow from a to b: the top run of one colour, as far as it fits. */
export function flow(tubes: Tubes, a: number, b: number): number {
  const from = tubes[a]!
  const to = tubes[b]!
  if (a === b || !from.length || to.length === SIZE || full(from)) return 0
  const colour = from.at(-1)
  if (to.length && to.at(-1) !== colour) return 0
  let run = 1
  while (run < from.length && from[from.length - 1 - run] === colour) run++
  // Moving a tube that already holds one colour into an empty one changes nothing.
  if (!to.length && run === from.length) return 0
  return Math.min(run, SIZE - to.length)
}

export function pour(tubes: Tubes, a: number, b: number): number {
  const n = flow(tubes, a, b)
  for (let i = 0; i < n; i++) tubes[b]!.push(tubes[a]!.pop()!)
  return n
}

/** Colour changes inside tubes, plus runs of a colour beyond the first. Each pour removes at most one. */
function left(tubes: Tubes): number {
  let runs = 0
  const seen = new Set<number>()
  for (const tube of tubes) tube.forEach((c, i) => (i === 0 || tube[i - 1] !== c) && (runs++, seen.add(c)))
  return runs - seen.size
}

/** The same position whatever order the tubes stand in. */
const keyOf = (tubes: Tubes) => tubes.map((t) => t.join('')).sort().join('|')

interface Node {
  tubes: Tubes
  cost: number
  from: Node | null
  move: [number, number]
}

/**
 * Best-first search over positions. Returns the pours that solve it, or null when it gives up or no solution exists.
 * The estimate never counts more pours than are needed, so a small `greed` keeps solutions short.
 */
export function solve(tubes: Tubes, budget = 30_000, greed = 1.4): [number, number][] | null {
  const queue: Node[][] = []
  const add = (node: Node) => {
    const rank = Math.round((node.cost + greed * left(node.tubes)) * 2)
    ;(queue[rank] ??= []).push(node)
  }
  const seen = new Set<string>([keyOf(tubes)])
  add({ tubes, cost: 0, from: null, move: [0, 0] })
  while (budget-- > 0) {
    const bucket = queue.find((b) => b?.length)
    if (!bucket) return null
    const node = bucket.pop()!
    if (solved(node.tubes)) {
      const path: [number, number][] = []
      for (let n = node; n.from; n = n.from) path.unshift(n.move)
      return path
    }
    let empty = false
    for (let a = 0; a < tubes.length; a++) {
      empty = false
      for (let b = 0; b < tubes.length; b++) {
        if (!flow(node.tubes, a, b)) continue
        // One empty tube is as good as another.
        if (!node.tubes[b]!.length) {
          if (empty) continue
          empty = true
        }
        const next = node.tubes.map((t) => [...t])
        pour(next, a, b)
        const key = keyOf(next)
        if (seen.has(key)) continue
        seen.add(key)
        add({ tubes: next, cost: node.cost + 1, from: node, move: [a, b] })
      }
    }
  }
  return null
}

/** A level with two empty tubes that the solver has solved. `par` is the length of its solution. */
export function make(level: number): { tubes: Tubes; par: number } {
  const n = colours(level)
  for (let seed = level * 1000; ; seed++) {
    const rng = new Rng(seed)
    const units = rng.shuffle(Array.from({ length: n * SIZE }, (_, i) => i % n))
    const tubes: Tubes = Array.from({ length: n }, (_, i) => units.slice(i * SIZE, (i + 1) * SIZE))
    tubes.push([], [])
    if (tubes.some(full)) continue
    const path = solve(tubes)
    if (path) return { tubes, par: path.length }
  }
}
