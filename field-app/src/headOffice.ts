/**
 * A stand-in for the head office server, inside the app, so the demo runs without a backend. The "network" switch in
 * the app turns it off; `loseReplies` makes it store a submission and then fail, as a dropped mobile connection does.
 * It stores each submission id once.
 */
import type { Send, Submission } from './outbox.ts'

export interface HeadOffice {
  online: boolean
  /** Share of replies lost after storing, from 0 to 1. */
  loseReplies: number
  records: Map<string, Submission>
  send: Send
}

export function createHeadOffice(random: () => number = Math.random): HeadOffice {
  const office: HeadOffice = {
    online: true,
    loseReplies: 0,
    records: new Map(),
    send: async (submission) => {
      if (!office.online) throw new Error('offline')
      if (!office.records.has(submission.id)) office.records.set(submission.id, submission)
      if (random() < office.loseReplies) throw new Error('reply lost')
    },
  }
  return office
}
