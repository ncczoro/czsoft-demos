/**
 * The outbox, shared with the field-app demo: delivery results wait here until the office accepts them. It keeps
 * their order, retries with a growing delay, and gives every submission an id, so a retry after a lost reply
 * cannot create a second record. `jobId` is the stop's order number.
 */

export interface Submission {
  /** Unique per submission; the server stores each id once. */
  id: string
  jobId: string
  finishedAt: string
  payload: unknown
}

export interface Entry extends Submission {
  attempts: number
  /** Epoch milliseconds before which the entry is not retried. */
  nextTryAt: number
  lastError?: string
}

export interface Sent {
  id: string
  jobId: string
  sentAt: string
}

/** Sends one submission. Resolves when the server has stored it; rejects on any failure, including a lost reply. */
export type Send = (submission: Submission) => Promise<void>

/** 5 s, 10 s, 20 s… up to 5 minutes between tries. */
export function backoff(attempts: number): number {
  return Math.min(5_000 * 2 ** Math.max(0, attempts - 1), 300_000)
}

export function enqueue(outbox: Entry[], submission: Submission): Entry[] {
  if (outbox.some((e) => e.id === submission.id)) return outbox
  return [...outbox, { ...submission, attempts: 0, nextTryAt: 0 }]
}

/**
 * Sends waiting entries in order, oldest first, and stops at the first failure so later results never overtake
 * an earlier one. With `force`, entries are tried even if their retry time has not come yet.
 */
export async function flush(outbox: Entry[], send: Send, now: number, force = false): Promise<{ outbox: Entry[]; sent: Sent[] }> {
  const rest = [...outbox]
  const sent: Sent[] = []
  while (rest.length) {
    const head = rest[0]
    if (!force && head.nextTryAt > now) break
    try {
      await send({ id: head.id, jobId: head.jobId, finishedAt: head.finishedAt, payload: head.payload })
      sent.push({ id: head.id, jobId: head.jobId, sentAt: new Date(now).toISOString() })
      rest.shift()
    } catch (error) {
      const attempts = head.attempts + 1
      rest[0] = { ...head, attempts, nextTryAt: now + backoff(attempts), lastError: error instanceof Error ? error.message : String(error) }
      break
    }
  }
  return { outbox: rest, sent }
}

/** A short random id, good enough to tell submissions apart (not a security token). */
export function newId(random: () => number = Math.random): string {
  return Array.from({ length: 12 }, () => '0123456789abcdefghjkmnpqrstvwxyz'[Math.floor(random() * 32)]).join('')
}
