import type { Fx } from './fx.ts'
import type { Pen } from './pen.ts'
import type { Rng } from './rng.ts'
import type { Sfx } from './sfx.ts'

/** Every game is drawn on the same portrait stage; the engine scales it to the screen it is on. */
export const W = 360
export const H = 640

export type Lang = 'vi' | 'en'
export type Dir = 'left' | 'right' | 'up' | 'down'

/** A game's own words. Both languages must have the same keys: `define` makes the compiler check it. */
export interface GameText {
  title: string
  /** One to three short lines, shown before the game starts and read out by screen readers. */
  how: readonly string[]
  /** A choice before the game starts, such as the difficulty or who plays. */
  options?: readonly string[]
}

export interface Result {
  /** true: won, false: lost, undefined: a run that ended, neither won nor lost. */
  won?: boolean
  /** Replaces the standard "You win" or "Game over". */
  title?: string
  lines?: readonly string[]
  /** Compared with the best result kept in this browser. */
  score?: number
  /** Offer the next level. */
  next?: boolean
  /** Milliseconds before the result covers the board, so the last move can be seen. */
  delay?: number
}

/** What the engine calls. A game implements only what it needs. */
export interface Game<S = unknown> {
  /** The rules' state. Tests, posters and the smoke test read it. */
  readonly state: S
  /** Runs 60 times a second while playing, whatever the screen's refresh rate. */
  update?(dt: number): void
  draw(p: Pen): void
  /** Draw every frame. Without it the engine draws only after input and during effects, to save battery. */
  live?: boolean
  /** A press and release in one place. */
  tap?(x: number, y: number): void
  /** Fires each time a finger travels far enough one way. Arrow keys fire it too. */
  swipe?(dir: Dir): void
  down?(x: number, y: number, finger: number): void
  move?(x: number, y: number, finger: number): void
  up?(x: number, y: number, finger: number, cancelled: boolean): void
  /** 'left' | 'right' | 'up' | 'down' | 'ok' | 'back' or the character typed. Return true when used. */
  key?(key: string): boolean | void
  keyup?(key: string): void
}

/** What a game gets from the engine. */
export interface Ctx<T extends GameText = GameText> {
  readonly lang: Lang
  readonly t: T
  readonly rng: Rng
  readonly sfx: Sfx
  readonly fx: Fx
  /** The visitor asked for less motion: skip decoration, keep what the game needs. */
  readonly reduced: boolean
  /** Index of the chosen start option. */
  readonly option: number
  /** 1 and up, for games with levels. */
  readonly level: number
  /** Best result in this browser, 0 when there is none. */
  readonly best: number
  /** The numbers above the stage. */
  hud(...items: readonly (readonly [label: string, value: string | number])[]): void
  /** Tells screen-reader users what happened. */
  say(text: string): void
  /** Keep drawing for a while (default 400 ms). */
  wake(ms?: number): void
  /** Runs `then` after `ms` of play. Stops with the game: pausing holds it back. */
  after(ms: number, then: () => void): void
  end(result: Result): void
  load<V>(key: string, fallback: V): V
  save(key: string, value: unknown): void
}

export interface GameDef<T extends GameText = GameText, S = unknown> {
  id: string
  /** Colour around the stage, so the game fills the screen. */
  bg: string
  text: Record<Lang, T>
  /** Keeps a level number between visits. */
  levels?: boolean
  /** The best result is the lowest one (moves, seconds). */
  lowest?: boolean
  make(ctx: Ctx<T>): Game<S>
}

/** Infers the text type from both languages, so a missing string is a compile error. */
export function define<T extends GameText, S>(def: GameDef<T, S>): GameDef<T, S> {
  return def
}
