import { Rng } from '../../engine/rng.ts'

/** Up, right, down, left. */
export const STEP = [[0, -1], [1, 0], [0, 1], [-1, 0]] as const

export interface Arrow {
  /** Cells from tail to head. */
  cells: number[]
  dir: number
  gone: boolean
}
export interface State {
  cols: number
  rows: number
  arrows: Arrow[]
  hearts: number
}

/** The cells between an arrow's head and the edge it points to. */
export function path(cols: number, rows: number, head: number, dir: number): number[] {
  const [dx, dy] = STEP[dir]!
  const out: number[] = []
  for (let x = (head % cols) + dx, y = Math.floor(head / cols) + dy; x >= 0 && y >= 0 && x < cols && y < rows; x += dx, y += dy) out.push(y * cols + x)
  return out
}

/** The arrow in the way, or null when the road is clear. */
export function blocker(s: State, arrow: Arrow): Arrow | null {
  for (const cell of path(s.cols, s.rows, arrow.cells.at(-1)!, arrow.dir)) {
    const hit = s.arrows.find((a) => !a.gone && a.cells.includes(cell))
    if (hit) return hit
  }
  return null
}

/** Sends an arrow away. A blocked one costs a heart and is returned with what stopped it. */
export function send(s: State, arrow: Arrow): Arrow | null {
  const hit = blocker(s, arrow)
  if (hit) s.hearts--
  else arrow.gone = true
  return hit
}

export const size = (level: number): [number, number] => {
  const cols = Math.min(5 + Math.floor(level / 3), 11)
  return [cols, Math.round(cols * 1.3)]
}

/**
 * Builds the puzzle backwards. Each new arrow must have a clear road past every arrow already there,
 * so taking them away in the opposite order always works. Taking an arrow away never blocks another one,
 * which is why no order of play can get stuck.
 */
export function make(level: number): State {
  const rng = new Rng(level * 101)
  const [cols, rows] = size(level)
  const taken = new Uint8Array(cols * rows)
  const arrows: Arrow[] = []
  const longest = 3 + Math.min(6, Math.floor(level / 2))
  for (let miss = 0; miss < 500; ) {
    const free = [...taken.keys()].filter((cell) => !taken[cell])
    if (free.length < 2) break
    const head = rng.pick(free)
    const dir = rng.int(4)
    const road = path(cols, rows, head, dir)
    if (road.some((cell) => taken[cell])) {
      miss++
      continue
    }
    // The body grows back from the head, never into the arrow's own road.
    const cells = [head]
    const [dx, dy] = STEP[dir]!
    const wanted = 2 + rng.int(longest)
    let at = head
    let back: readonly [number, number] = [-dx, -dy]
    while (cells.length < wanted) {
      const open = STEP.filter(([sx, sy]) => {
        const x = (at % cols) + sx
        const y = Math.floor(at / cols) + sy
        const cell = y * cols + x
        return x >= 0 && y >= 0 && x < cols && y < rows && !taken[cell] && !cells.includes(cell) && !road.includes(cell)
      })
      // The cell behind the head comes first, so the head always shows which way it points.
      const next = cells.length === 1 ? open.find((o) => o[0] === back[0] && o[1] === back[1]) : open.length ? (rng.chance(0.6) && open.includes(back as never) ? back : rng.pick(open)) : undefined
      if (!next) break
      back = next
      at += next[1] * cols + next[0]
      cells.push(at)
    }
    if (cells.length < 2) {
      miss++
      continue
    }
    for (const cell of cells) taken[cell] = 1
    arrows.push({ cells: cells.reverse(), dir, gone: false })
    miss = 0
  }
  return { cols, rows, arrows, hearts: 3 }
}
