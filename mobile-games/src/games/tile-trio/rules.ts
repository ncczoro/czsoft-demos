import { Rng } from '../../engine/rng.ts'

/** The tray holds seven; three of a kind leave it. */
export const TRAY = 7

/** Positions are in half tiles, so a tile can lie across two or four below it. */
export interface Tile {
  x: number
  y: number
  z: number
  kind: number
  gone: boolean
}
export interface State {
  tiles: Tile[]
  /** Kinds in the tray, equal ones side by side. */
  tray: number[]
}

export const covered = (tiles: readonly Tile[], t: Tile): boolean =>
  tiles.some((u) => !u.gone && u.z > t.z && Math.abs(u.x - t.x) < 2 && Math.abs(u.y - t.y) < 2)
export const open = (s: State): number[] => s.tiles.flatMap((t, i) => (!t.gone && !covered(s.tiles, t) ? [i] : []))

/** Adds a kind to the tray beside its equals; three of them leave. Returns where it landed and whether they left. */
export function stow(tray: number[], kind: number): { at: number; trio: boolean } {
  const last = tray.lastIndexOf(kind)
  const at = last < 0 ? tray.length : last + 1
  tray.splice(at, 0, kind)
  const trio = tray[at - 2] === kind
  if (trio) tray.splice(at - 2, 3)
  return { at, trio }
}

export function take(s: State, i: number): { at: number; trio: boolean } | null {
  const tile = s.tiles[i]
  if (!tile || tile.gone || covered(s.tiles, tile) || s.tray.length >= TRAY) return null
  tile.gone = true
  return stow(s.tray, tile.kind)
}

/** Depth-first search for an order that clears the table; null when none is found within the budget. */
export function solve(s: State, budget = 4000): number[] | null {
  const tiles = s.tiles.map((t) => ({ ...t }))
  const seen = new Set<string>()
  const search = (tray: number[]): number[] | null => {
    const free = open({ tiles, tray })
    if (!free.length) return tiles.every((t) => t.gone) ? [] : null
    if (tray.length >= TRAY) return null
    const key = tiles.map((t) => (t.gone ? 1 : 0)).join('')
    if (seen.has(key) || budget-- <= 0) return null
    seen.add(key)
    const rank = (i: number) => {
      const kind = tiles[i]!.kind
      return tray.filter((k) => k === kind).length * 4 + free.filter((f) => tiles[f]!.kind === kind).length
    }
    // One tile of each kind first, the kind closest to a trio in front.
    for (const i of free.sort((a, b) => rank(b) - rank(a))) {
      const next = [...tray]
      tiles[i]!.gone = true
      stow(next, tiles[i]!.kind)
      const rest = search(next)
      if (rest) return tiles[i]!.gone = false, [i, ...rest]
      tiles[i]!.gone = false
    }
    return null
  }
  return search([...s.tray])
}

export const COLS = 7
export const ROWS = 8
export function make(level: number): State {
  const rng = new Rng(level * 389)
  const wanted = Math.min(18 + level * 6, 84)
  const kinds = Math.min(5 + Math.floor(level / 2), 14)
  const tiles: Tile[] = []
  // Layers shrink towards the top and shift by half a tile; each is its own mirror image.
  for (let z = 0; tiles.length < wanted && z < 9; z++) {
    const shift = z % 2
    const cells: [number, number][] = []
    for (let y = shift + (z >> 1); y <= (ROWS - 1) * 2 - shift - (z >> 1); y += 2) {
      for (let x = shift + (z >> 2) * 2; x <= COLS - 1; x += 2) if (rng.chance(z ? 0.62 : 0.78)) cells.push([x, y])
    }
    for (const [x, y] of rng.shuffle(cells)) {
      if (tiles.length >= wanted) break
      tiles.push({ x, y, z, kind: 0, gone: false })
      const mirror = (COLS - 1) * 2 - x
      if (mirror !== x && tiles.length < wanted) tiles.push({ x: mirror, y, z, kind: 0, gone: false })
    }
  }
  while (tiles.length % 3) tiles.pop()
  // Clear the table in a random order that is allowed, handing out kinds so that at most `loose` trios are
  // unfinished at a time. Taking the tiles in that order never fills the tray: every deal can be won.
  const loose = level < 5 ? 2 : 3
  const s: State = { tiles, tray: [] }
  const unfinished: { kind: number; left: number }[] = []
  let kind = rng.int(kinds)
  for (let n = tiles.length; n > 0; n--) {
    const at = rng.pick(open(s))
    const trios = unfinished.reduce((sum, g) => sum + g.left, 0)
    if (!unfinished.length || (unfinished.length < loose && trios < n && rng.chance(0.55))) unfinished.push({ kind: (kind = (kind + 1 + rng.int(kinds - 1)) % kinds), left: 3 })
    const group = rng.pick(unfinished)
    tiles[at]!.kind = group.kind
    tiles[at]!.gone = true
    if (!--group.left) unfinished.splice(unfinished.indexOf(group), 1)
  }
  for (const tile of tiles) tile.gone = false
  return s
}
