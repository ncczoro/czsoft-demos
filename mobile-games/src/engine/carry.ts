interface Rules {
  /** The place under a point, or -1. */
  at(x: number, y: number): number
  /** May the piece at this place be picked up? */
  can(place: number): boolean
  /** Puts the piece down. False when it may not go there. `to` can be -1 after a drag. */
  drop(from: number, to: number): boolean
  pick?(place: number): void
}

/** Moves pieces from place to place by dragging, by two taps, or by keyboard, so no game needs a drag (WCAG 2.5.7). */
export class Carry {
  /** Where the lifted piece came from, or -1. */
  from = -1
  dragging = false
  x = 0
  y = 0
  private start = -1
  private sx = 0
  private sy = 0
  private fresh = false
  private rules: Rules

  constructor(rules: Rules) {
    this.rules = rules
  }

  down(x: number, y: number): void {
    this.x = this.sx = x
    this.y = this.sy = y
    this.start = this.rules.at(x, y)
    this.fresh = this.from < 0
    if (this.fresh) this.take(this.start)
  }
  move(x: number, y: number): void {
    this.x = x
    this.y = y
    if (this.dragging || Math.hypot(x - this.sx, y - this.sy) <= 12) return
    if (this.start !== this.from) this.take(this.start)
    this.dragging = this.from >= 0
  }
  up(x: number, y: number, cancelled: boolean): void {
    if (!this.dragging) return
    const from = this.from
    this.release()
    if (!cancelled) this.rules.drop(from, this.rules.at(x, y))
  }
  /** Returns true when the tap was about a piece. */
  tap(x: number, y: number): boolean {
    if (this.from < 0) return false
    // The first tap lifts the piece; it waits for the second.
    if (this.fresh) this.fresh = false
    else this.put(this.rules.at(x, y))
    return true
  }
  /** Enter on the keyboard: lift, then put down. */
  ok(place: number): void {
    if (this.from >= 0) this.put(place)
    else this.take(place)
  }
  release(): void {
    this.from = -1
    this.dragging = false
  }

  private take(place: number): void {
    this.from = place >= 0 && this.rules.can(place) ? place : -1
    if (this.from >= 0) this.rules.pick?.(place)
  }
  private put(to: number): void {
    const from = this.from
    this.release()
    if (to !== from && to >= 0 && !this.rules.drop(from, to)) this.take(to)
  }
}
