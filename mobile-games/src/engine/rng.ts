/** Seeded random numbers (mulberry32): the same seed always gives the same level, on every device. */
export class Rng {
  private s: number
  constructor(seed: number) {
    this.s = seed >>> 0
  }
  /** 0 ≤ n < 1 */
  next(): number {
    this.s = (this.s + 0x6d2b79f5) >>> 0
    let t = this.s
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
  /** A whole number from 0 to n − 1. */
  int(n: number): number {
    return Math.floor(this.next() * n)
  }
  /** From a to b. */
  range(a: number, b: number): number {
    return a + this.next() * (b - a)
  }
  chance(p: number): boolean {
    return this.next() < p
  }
  pick<T>(list: readonly T[]): T {
    return list[this.int(list.length)]!
  }
  /** Shuffles in place and returns the list (Fisher–Yates). */
  shuffle<T>(list: T[]): T[] {
    for (let i = list.length - 1; i > 0; i--) {
      const j = this.int(i + 1)
      const a = list[i]!
      list[i] = list[j]!
      list[j] = a
    }
    return list
  }
}

/** One number per day, the same for everyone in the world: days since 1970 in UTC. */
export const today = (now = Date.now()): number => Math.floor(now / 86_400_000)
