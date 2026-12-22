/** Everything the app keeps on the phone, saved as one JSON value after every change. */
import type { Lang } from './catalog.ts'
import type { Entry } from './points.ts'

export interface State {
  version: 1
  lang: Lang
  ledger: Entry[]
  /** Codes the simulated counter has accepted. In a real system the server keeps these. */
  usedCodes: string[]
}

export const KEY = 'loyalty-app/state'

export const fresh = (lang: Lang = 'vi'): State => ({ version: 1, lang, ledger: [], usedCodes: [] })

export interface Storage {
  getItem(key: string): Promise<string | null>
  setItem(key: string, value: string): Promise<void>
}

/** The saved state, or null on first launch. Unreadable data counts as a first launch. */
export async function load(storage: Storage): Promise<State | null> {
  try {
    const raw = await storage.getItem(KEY)
    const parsed = raw ? (JSON.parse(raw) as State) : null
    return parsed?.version === 1 && Array.isArray(parsed.ledger) ? { ...fresh(), ...parsed } : null
  } catch {
    return null
  }
}

export async function save(storage: Storage, state: State): Promise<void> {
  await storage.setItem(KEY, JSON.stringify(state))
}
