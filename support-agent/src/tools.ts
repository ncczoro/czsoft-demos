/**
 * The tools the model may call, and the code that runs them. Every call is checked and logged:
 * an order is shown or changed only after the customer gives its code and the last four digits of the phone
 * number, either in the same call or earlier in the conversation.
 */
import { RETURN_DAYS, WARRANTY_MONTHS } from './shop.ts'
import { addDays, daysBetween, normaliseCode, type Order, type Store } from './store.ts'

export interface Session {
  id: string
  verified: Set<string>
}

export interface Step {
  tool: string
  args: Record<string, unknown>
  ok: boolean
  outcome: string
  amount?: number
}

const orderArgs = {
  order_code: { type: 'string', description: 'Order code such as DH1001' },
  phone_last4: {
    type: 'string',
    description: 'Last 4 digits of the phone number on the order, exactly as the customer gave them. Omit if the customer has not given them.',
  },
}

export const TOOLS = [
  {
    type: 'function',
    function: {
      name: 'lookup_order',
      description: 'Look up an order: status, items with line numbers, delivery dates, tracking and refund requests.',
      parameters: { type: 'object', properties: orderArgs, required: ['order_code'] },
    },
  },
  {
    type: 'function',
    function: {
      name: 'cancel_order',
      description: 'Cancel an order that has not been shipped yet. Only when the customer asks to cancel.',
      parameters: { type: 'object', properties: orderArgs, required: ['order_code'] },
    },
  },
  {
    type: 'function',
    function: {
      name: 'request_refund',
      description:
        'Send a refund request for a delivered order to staff for approval. It does not pay anything. The system computes the amount from the order.',
      parameters: {
        type: 'object',
        properties: {
          ...orderArgs,
          items: {
            type: 'array',
            items: { type: 'string' },
            description: 'The items to return, in the customer\'s words, for example ["nồi chiên"]. Omit if they named none.',
          },
          lines: {
            type: 'array',
            items: { type: 'integer' },
            description: 'Line numbers of the items to return, if known from lookup_order.',
          },
          reason: { type: 'string', description: "The customer's reason, in their words" },
        },
        required: ['order_code'],
      },
    },
  },
  {
    type: 'function',
    function: {
      name: 'handoff',
      description: 'Pass the conversation to a human staff member, when the customer asks for a person or is upset.',
      parameters: {
        type: 'object',
        properties: { summary: { type: 'string', description: 'One or two sentences for the staff member' } },
        required: ['summary'],
      },
    },
  },
] as const

const notVerified = (args: Record<string, unknown>) =>
  String(args.phone_last4 ?? '').trim()
    ? {
        error: 'no_match',
        next: 'Tell the customer that this order code and these phone digits do not match any order, and ask them to check both. Do not say whether the order exists.',
      }
    : { error: 'phone_digits_needed', next: 'Ask the customer for the last 4 digits of the phone number on the order.' }

function view(order: Order, store: Store) {
  const daysLeft = order.deliveredAt ? RETURN_DAYS - daysBetween(order.deliveredAt, store.today) : null
  const requested = new Set(
    store
      .refunds(order.code)
      .filter((r) => r.status !== 'rejected')
      .flatMap((r) => r.lines),
  )
  return {
    order_code: order.code,
    status: order.status,
    ordered_at: order.orderedAt,
    delivered_at: order.deliveredAt,
    delivered_days_ago: order.deliveredAt ? daysBetween(order.deliveredAt, store.today) : null,
    expected_delivery: order.eta,
    expected_delivery_in_days: order.eta ? daysBetween(store.today, order.eta) : null,
    payment: order.payment,
    items: order.items.map((item) => ({
      ...item,
      can_return_now:
        order.status === 'delivered' && daysLeft !== null && daysLeft >= 0 && !requested.has(item.line),
      refund_already_requested: requested.has(item.line),
    })),
    total: order.total,
    tracking: order.events.map((e) => ({ date: e.date, event_vi: e.vi, event_en: e.en })),
    refund_requests: store.refunds(order.code).map((r) => ({ lines: r.lines, amount: r.amount, status: r.status })),
    return_period:
      daysLeft === null
        ? 'not delivered yet'
        : daysLeft >= 0
          ? `open until ${addDays(order.deliveredAt!, RETURN_DAYS)} (${daysLeft} days left)`
          : `ended on ${addDays(order.deliveredAt!, RETURN_DAYS)}; use the ${WARRANTY_MONTHS}-month warranty instead`,
    warranty_until: order.deliveredAt ? addDays(order.deliveredAt, WARRANTY_MONTHS * 30) : null,
    today: store.today,
  }
}

const fold = (text: string) =>
  text
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .replace(/[đĐ]/g, 'd')
    .toLowerCase()
const wordsOf = (text: string) => fold(text).split(/[^a-z0-9]+/).filter((w) => w.length > 1)

/** The lines whose Vietnamese or English names share the most words with what the customer said ("nồi chiên", "air fryer"). */
export function matchItems(order: Order, names: string[]): number[] {
  const lines = new Set<number>()
  for (const name of names) {
    const wanted = wordsOf(name)
    const scored = order.items.map((item) => ({
      line: item.line,
      score: Math.max(...[item.name, item.en].map((n) => wordsOf(n).filter((w) => wanted.includes(w)).length)),
    }))
    const best = Math.max(0, ...scored.map((s) => s.score))
    if (best > 0) for (const s of scored) if (s.score === best) lines.add(s.line)
  }
  return [...lines]
}

/** Runs one tool call. Returns the JSON the model sees and a step for the page and the log. */
export function runTool(name: string, raw: unknown, store: Store, session: Session): { content: string; step: Step } {
  const args = (raw && typeof raw === 'object' ? raw : {}) as Record<string, unknown>
  const done = (ok: boolean, outcome: string, body: Record<string, unknown>, amount?: number) => {
    store.log(session.id, name, args, outcome)
    return { content: JSON.stringify(body), step: { tool: name, args, ok, outcome, ...(amount === undefined ? {} : { amount }) } }
  }

  /** The order, if the customer has proved it is theirs now or earlier in this conversation. */
  const verified = (): Order | null => {
    const code = normaliseCode(String(args.order_code ?? ''))
    const phone = String(args.phone_last4 ?? '').trim()
    if (phone) {
      const order = store.verify(code, phone)
      if (order) session.verified.add(order.code)
      return order
    }
    return session.verified.has(code) ? store.order(code) : null
  }

  switch (name) {
    case 'lookup_order': {
      const order = verified()
      if (!order) return done(false, 'not_verified', notVerified(args))
      return done(true, 'shown', view(order, store))
    }
    case 'cancel_order': {
      const order = verified()
      if (!order) return done(false, 'not_verified', notVerified(args))
      const result = store.cancel(order.code)
      if (!result.ok) {
        return done(false, result.error, { error: result.error, ...result.detail, next: 'Explain that only orders not yet shipped can be cancelled.' })
      }
      return done(true, 'cancelled', { order_code: order.code, status: 'cancelled' })
    }
    case 'request_refund': {
      const order = verified()
      if (!order) return done(false, 'not_verified', notVerified(args))
      let lines = Array.isArray(args.lines) ? args.lines.map(Number).filter(Number.isInteger) : []
      if (!lines.length && Array.isArray(args.items)) lines = matchItems(order, args.items.map(String))
      if (!lines.length && order.items.length === 1) lines = [order.items[0].line]
      if (!lines.length) {
        const items = order.items.map(({ line, name, en }) => ({ line, name, name_en: en }))
        return done(false, 'lines_required', { error: 'lines_required', items, next: 'If one of these is what the customer meant, call request_refund again with its line number. Otherwise ask which item they mean.' })
      }
      const result = store.requestRefund(order.code, lines, String(args.reason ?? '').trim() || 'Khách yêu cầu / customer request')
      if (!result.ok) {
        const next =
          result.error === 'return_window_passed'
            ? `The ${RETURN_DAYS}-day return period has passed. Offer the ${WARRANTY_MONTHS}-month warranty instead.`
            : result.error === 'already_requested'
              ? 'A refund request for these items already exists and is waiting for staff.'
              : 'Explain the problem to the customer.'
        return done(false, result.error, { error: result.error, ...result.detail, next })
      }
      const r = result.value
      return done(
        true,
        'requested',
        {
          request_id: r.id,
          status: 'waiting_for_staff_approval',
          amount: r.amount,
          next: 'Tell the customer the request was sent and staff will review it; nothing has been refunded yet.',
        },
        r.amount,
      )
    }
    case 'handoff': {
      const id = store.handoff(session.id, String(args.summary ?? ''))
      return done(true, 'handed_off', { ticket: id, next: 'Tell the customer a staff member will reply here during working hours, 8:00 to 21:00.' })
    }
    default:
      return done(false, 'unknown_tool', { error: 'unknown_tool' })
  }
}
