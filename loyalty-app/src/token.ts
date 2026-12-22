/**
 * The member card's QR code. It carries the member id, a 30-second time step and an HMAC of both, so the
 * counter can check it without a network round trip to the phone, and a screenshot or photo of the code stops
 * working within about a minute. Each code is accepted once.
 */
import { hex, hmacSha256, utf8 } from './sha256.ts'

export const STEP_MS = 30_000
const PREFIX = 'CZK1'

export const stepAt = (now: number) => Math.floor(now / STEP_MS)

/** Seconds until the code on screen changes. */
export const secondsLeft = (now: number) => Math.ceil((STEP_MS - (now % STEP_MS)) / 1000)

function mac(secret: string, memberId: string, step: number): string {
  // 10 bytes (80 bits) of the HMAC: plenty against guessing within a 30-second window, and a smaller QR code.
  return hex(hmacSha256(utf8(secret), utf8(`${memberId}.${step}`))).slice(0, 20)
}

export function codeFor(secret: string, memberId: string, now: number): string {
  const step = stepAt(now)
  return `${PREFIX}.${memberId}.${step}.${mac(secret, memberId, step)}`
}

export type Verdict =
  | { ok: true; memberId: string; step: number }
  | { ok: false; why: 'format' | 'unknown-member' | 'bad-signature' | 'expired' | 'used' }

/**
 * Checks a scanned code. Accepts the current step and one either side, for phone clocks that drift a little.
 * `used` holds codes already accepted; a code is added to it when it passes.
 */
export function verify(code: string, secretFor: (memberId: string) => string | undefined, now: number, used: Set<string>): Verdict {
  const parts = code.trim().split('.')
  if (parts.length !== 4 || parts[0] !== PREFIX || !/^\d+$/.test(parts[2]) || !/^[0-9a-f]{20}$/.test(parts[3])) return { ok: false, why: 'format' }
  const [, memberId, stepText, signature] = parts
  const secret = secretFor(memberId)
  if (!secret) return { ok: false, why: 'unknown-member' }
  const step = Number(stepText)
  if (!same(mac(secret, memberId, step), signature)) return { ok: false, why: 'bad-signature' }
  if (Math.abs(step - stepAt(now)) > 1) return { ok: false, why: 'expired' }
  const key = `${memberId}.${step}`
  if (used.has(key)) return { ok: false, why: 'used' }
  used.add(key)
  return { ok: true, memberId, step }
}

/** Compares two strings in time that does not depend on where they differ. */
function same(a: string, b: string): boolean {
  if (a.length !== b.length) return false
  let diff = 0
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i)
  return diff === 0
}
