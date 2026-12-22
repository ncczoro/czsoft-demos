/** Everything the app keeps on the phone, saved as one JSON value after every change. */
import type { Outcome } from './delivery.ts'
import type { Entry, Sent } from './outbox.ts'
import type { Lang } from './stops.ts'

export interface State {
  version: 1
  lang: Lang
  /** Stop ids in driving order. */
  order: string[]
  outcomes: Record<string, Outcome>
  outbox: Entry[]
  sent: Sent[]
}

export const KEY = 'delivery-app/state'

export interface Storage {
  getItem(key: string): Promise<string | null>
  setItem(key: string, value: string): Promise<void>
}

/** The saved state, or null on first launch. Unreadable data counts as a first launch. */
export async function load(storage: Storage): Promise<State | null> {
  try {
    const raw = await storage.getItem(KEY)
    const parsed = raw ? (JSON.parse(raw) as State) : null
    return parsed?.version === 1 && Array.isArray(parsed.order) ? parsed : null
  } catch {
    return null
  }
}

export async function save(storage: Storage, state: State): Promise<void> {
  await storage.setItem(KEY, JSON.stringify(state))
}
