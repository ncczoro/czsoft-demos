import type { Rng } from '../../engine/rng.ts'

/** Each layer is a list of rows; an x is a tile. `x` and `y` move the layer, in tiles, so upper layers can sit between lower ones. */
interface Layer {
  x: number
  y: number
  rows: string[]
}
const LAYOUTS: Layer[][] = [
  // Pyramid: 48 + 16 + 4 + ... = 68 tiles
  [
    { x: 1, y: 0, rows: ['xxxxxx', 'xxxxxx', 'xxxxxx', 'xxxxxx', 'xxxxxx', 'xxxxxx', 'xxxxxx'] },
    { x: 2, y: 1.5, rows: ['xxxx', 'xxxx', 'xxxx', 'xxxx'] },
    { x: 3, y: 2.5, rows: ['xx', 'xx'] },
  ],
  // Two towers
  [
    { x: 0, y: 0, rows: ['xxx..xxx', 'xxx..xxx', 'xxxxxxxx', '.xxxxxx.', 'xxxxxxxx', 'xxx..xxx', 'xxx..xxx'] },
    { x: 0.5, y: 0.5, rows: ['xx...xx', '.......', '..xxx..', '.......', '.......', 'xx...xx'] },
    { x: 0.5, y: 2, rows: ['..xxx..', '..xxx..'] },
  ],
  // Turtle
  [
    { x: 0, y: 0, rows: ['..xxxx..', '.xxxxxx.', 'xxxxxxxx', 'xxxxxxxx', 'xxxxxxxx', '.xxxxxx.', '..xxxx..'] },
    { x: 1, y: 1, rows: ['.xxxx.', 'xxxxxx', 'xxxxxx', 'xxxxxx', '.xxxx.'] },
    { x: 2.5, y: 2, rows: ['xxx', 'xxx', 'xxx'] },
    { x: 3, y: 3, rows: ['xx'].map((r) => r.slice(0, 1)) },
  ],
]
/** Different faces; every one is used at least twice. */
export const FACES = 18

export interface Tile {
  x: number
  y: number
  z: number
  face: number
  gone: boolean
}
export interface State {
  tiles: Tile[]
  /** Pairs in an order that clears the board. */
  way: [number, number][]
}

export function layout(level: number): Tile[] {
  const tiles = LAYOUTS[(level - 1) % LAYOUTS.length]!.flatMap(({ x, y, rows }, z) =>
    rows.flatMap((row, r) => [...row].flatMap((c, i) => (c === 'x' ? [{ x: x + i, y: y + r, z, face: -1, gone: false }] : []))),
  )
  // Pairs need an even number: leave out the last one if there is one too many.
  return tiles.length % 2 ? tiles.slice(0, -1) : tiles
}

/** A tile can be taken when nothing lies on it and its left or its right side is open. */
export function isFree(tiles: Tile[], i: number): boolean {
  const t = tiles[i]!
  if (t.gone) return false
  let left = false
  let right = false
  for (const o of tiles) {
    if (o.gone || o === t || Math.abs(o.y - t.y) >= 1) continue
    if (o.z === t.z + 1 && Math.abs(o.x - t.x) < 1) return false
    if (o.z !== t.z) continue
    if (o.x === t.x - 1) left = true
    if (o.x === t.x + 1) right = true
  }
  return !left || !right
}

/**
 * Gives faces to the tiles that are left by taking the board apart two at a time:
 * the order in which pairs were taken is then a way to clear it.
 */
export function deal(tiles: Tile[], rng: Rng): [number, number][] | null {
  const left = tiles.flatMap((t, i) => (t.gone ? [] : [i]))
  const pairs = left.length / 2
  for (let tries = 0; tries < 60; tries++) {
    const faces: number[] = []
    while (faces.length < pairs) faces.push(...rng.shuffle(Array.from({ length: FACES }, (_, i) => i)).slice(0, pairs - faces.length))
    const way: [number, number][] = []
    for (;;) {
      const free = left.filter((i) => isFree(tiles, i))
      if (free.length < 2) break
      // Tiles on top go first, so no tower is left standing at the end.
      const [a, b] = rng.shuffle(free).sort((p, q) => tiles[q]!.z - tiles[p]!.z + rng.range(-1.2, 1.2)) as [number, number]
      for (const i of [a, b]) {
        tiles[i]!.gone = true
        tiles[i]!.face = faces[way.length]!
      }
      way.push([a, b])
    }
    for (const i of left) tiles[i]!.gone = false
    if (way.length === pairs) return way
  }
  return null
}

export function start(level: number, rng: Rng): State {
  const tiles = layout(level)
  return { tiles, way: deal(tiles, rng)! }
}
/** Every pair that can be taken now. */
export function pairs(s: State): [number, number][] {
  const free = s.tiles.flatMap((_, i) => (isFree(s.tiles, i) ? [i] : []))
  return free.flatMap((a, n) => free.slice(n + 1).flatMap((b): [number, number][] => (s.tiles[a]!.face === s.tiles[b]!.face ? [[a, b]] : [])))
}
export function take(s: State, a: number, b: number): boolean {
  if (a === b || s.tiles[a]!.face !== s.tiles[b]!.face || !isFree(s.tiles, a) || !isFree(s.tiles, b)) return false
  s.tiles[a]!.gone = s.tiles[b]!.gone = true
  return true
}
export const left = (s: State): number => s.tiles.filter((t) => !t.gone).length
