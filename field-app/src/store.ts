/** Everything the app keeps on the phone, saved as one JSON value after every change. */
import type { Lang } from './checklists.ts'
import type { Answers } from './inspection.ts'
import type { Entry, Sent } from './outbox.ts'

export interface State {
  version: 1
  lang: Lang
  /** Answers per job id, saved as they are typed. */
  answers: Record<string, Answers>
  /** Jobs that were finished and put in the outbox. */
  finished: Record<string, string>
  outbox: Entry[]
  sent: Sent[]
}

export const KEY = 'field-app/state'

export const fresh = (lang: Lang = 'vi'): State => ({ version: 1, lang, answers: {}, finished: {}, outbox: [], sent: [] })

/** Async key-value storage: AsyncStorage on the phone, a Map in the tests. */
export interface Storage {
  getItem(key: string): Promise<string | null>
  setItem(key: string, value: string): Promise<void>
}

export async function load(storage: Storage): Promise<State> {
  try {
    const raw = await storage.getItem(KEY)
    const parsed = raw ? (JSON.parse(raw) as State) : null
    return parsed?.version === 1 ? { ...fresh(), ...parsed } : fresh()
  } catch {
    // Unreadable data must not lock a field worker out of the app.
    return fresh()
  }
}

export async function save(storage: Storage, state: State): Promise<void> {
  await storage.setItem(KEY, JSON.stringify(state))
}
