import { LEVELS } from './levels.ts'

export const N = 6
/** The row the way out is in. Car 0 is the one to get out. */
export const EXIT = 2

export interface Car {
  x: number
  y: number
  length: number
  across: boolean
}
export type Move = readonly [car: number, by: number]

/** A level is 36 letters, row by row: A is the car to free, dots are empty. */
export function read(map: string): Car[] {
  const cells = [...map]
  return [...new Set(cells.filter((c) => c !== '.'))].sort().map((name) => {
    const at = cells.flatMap((c, i) => (c === name ? [i] : []))
    return { x: at[0]! % N, y: Math.floor(at[0]! / N), length: at.length, across: at[1]! - at[0]! === 1 }
  })
}

const grid = (cars: readonly Car[]): Int8Array => {
  const out = new Int8Array(N * N).fill(-1)
  cars.forEach((car, n) => {
    for (let i = 0; i < car.length; i++) out[(car.y + (car.across ? 0 : i)) * N + car.x + (car.across ? i : 0)] = n
  })
  return out
}

/** How far a car can go back and forth from where it stands. The freed car may drive off the board. */
export function reach(cars: readonly Car[], n: number): [number, number] {
  const board = grid(cars)
  const car = cars[n]!
  const step = car.across ? 1 : N
  const at = car.y * N + car.x
  const along = car.across ? car.x : car.y
  let back = 0
  while (along - back > 0 && board[at - (back + 1) * step] === -1) back++
  let on = 0
  while (along + car.length + on < N && board[at + (car.length + on) * step] === -1) on++
  return [0 - back, on]
}

export const move = (cars: readonly Car[], [n, by]: Move): Car[] =>
  cars.map((car, i) => (i === n ? { ...car, x: car.x + (car.across ? by : 0), y: car.y + (car.across ? 0 : by) } : car))

export const free = (cars: readonly Car[]): boolean => cars[0]!.x + cars[0]!.length === N

/** Breadth-first search: the shortest way out, counting a slide of any length as one move. */
export function solve(start: readonly Car[]): Move[] | null {
  const key = (cars: readonly Car[]) => cars.map((c) => (c.across ? c.x : c.y)).join('')
  const from = new Map<string, { back: string; move: Move } | null>([[key(start), null]])
  let ring: (readonly Car[])[] = [start]
  while (ring.length) {
    const next: (readonly Car[])[] = []
    for (const cars of ring) {
      if (free(cars)) {
        const path: Move[] = []
        for (let k = key(cars), step = from.get(k); step; k = step.back, step = from.get(k)) path.unshift(step.move)
        return path
      }
      for (let n = 0; n < cars.length; n++) {
        const [a, b] = reach(cars, n)
        for (let by = a; by <= b; by++) {
          if (!by) continue
          const to = move(cars, [n, by])
          const k = key(to)
          if (from.has(k)) continue
          from.set(k, { back: key(cars), move: [n, by] })
          next.push(to)
        }
      }
    }
    ring = next
  }
  return null
}

export const load = (level: number): { cars: Car[]; par: number } => {
  const [par, map] = LEVELS[(level - 1) % LEVELS.length]!
  return { cars: read(map), par }
}
