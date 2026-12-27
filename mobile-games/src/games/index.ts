import type { GameDef } from '../engine/index.ts'

/** Every game, loaded only when it is opened. */
type Load = () => Promise<{ default: GameDef<any, any> }>

export const GAMES: Record<string, Load> = {
  'block-garden': () => import('./block-garden/game.ts'),
  'colour-pour': () => import('./colour-pour/game.ts'),
  'gem-cascade': () => import('./gem-cascade/game.ts'),
  'merge-cafe': () => import('./merge-cafe/game.ts'),
  'orchard-drop': () => import('./orchard-drop/game.ts'),
  'arrow-away': () => import('./arrow-away/game.ts'),
  'boarding-call': () => import('./boarding-call/game.ts'),
  'garden-pipes': () => import('./garden-pipes/game.ts'),
  'let-me-out': () => import('./let-me-out/game.ts'),
  'tile-trio': () => import('./tile-trio/game.ts'),
}
