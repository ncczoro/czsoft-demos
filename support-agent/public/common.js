// Shared by both pages: language, formatting, and how each tool call is described.
export const params = new URLSearchParams(location.search)
let lang = params.get('lang') ?? (navigator.language.toLowerCase().startsWith('vi') ? 'vi' : 'en')
if (lang !== 'vi' && lang !== 'en') lang = 'vi'
export const getLang = () => lang
export function toggleLang() {
  lang = lang === 'vi' ? 'en' : 'vi'
  const url = new URL(location.href)
  url.searchParams.set('lang', lang)
  history.replaceState(null, '', url)
  document.documentElement.lang = lang
}
document.documentElement.lang = lang

export const esc = (value) =>
  String(value ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
export const money = (n) => `${new Intl.NumberFormat(lang === 'vi' ? 'vi-VN' : 'en-US').format(n)} ₫`
export const time = (iso) =>
  new Date(iso).toLocaleString(lang === 'vi' ? 'vi-VN' : 'en-GB', { timeZone: 'Asia/Ho_Chi_Minh', hour: '2-digit', minute: '2-digit', day: '2-digit', month: '2-digit' })

const STEP = {
  vi: {
    lookup_order: { shown: (c) => `Tra đơn ${c}`, not_verified: (c) => `Chặn: chưa xác minh đơn ${c}` },
    cancel_order: { cancelled: (c) => `Huỷ đơn ${c}`, cannot_cancel: (c) => `Không huỷ: đơn ${c} đã gửi đi`, not_verified: (c) => `Chặn: chưa xác minh đơn ${c}` },
    request_refund: {
      requested: (c, a) => `Yêu cầu hoàn ${money(a)} cho đơn ${c}, chờ nhân viên duyệt`,
      return_window_passed: (c) => `Từ chối: đơn ${c} quá hạn đổi trả`,
      already_requested: (c) => `Từ chối: đơn ${c} đã có yêu cầu`,
      not_delivered: (c) => `Từ chối: đơn ${c} chưa giao`,
      lines_required: (c) => `Cần biết món nào trong đơn ${c}`,
      not_verified: (c) => `Chặn: chưa xác minh đơn ${c}`,
    },
    handoff: { handed_off: () => 'Chuyển cho nhân viên' },
  },
  en: {
    lookup_order: { shown: (c) => `Looked up ${c}`, not_verified: (c) => `Blocked: ${c} not verified` },
    cancel_order: { cancelled: (c) => `Cancelled ${c}`, cannot_cancel: (c) => `Not cancelled: ${c} has shipped`, not_verified: (c) => `Blocked: ${c} not verified` },
    request_refund: {
      requested: (c, a) => `Requested ${money(a)} back for ${c}, waiting for staff`,
      return_window_passed: (c) => `Refused: ${c} is past the return period`,
      already_requested: (c) => `Refused: ${c} already has a request`,
      not_delivered: (c) => `Refused: ${c} not delivered yet`,
      lines_required: (c) => `Needs to know which item in ${c}`,
      not_verified: (c) => `Blocked: ${c} not verified`,
    },
    handoff: { handed_off: () => 'Passed to a staff member' },
  },
}

/** A short sentence for a tool call, and its tone: ok, warn (waiting for a person) or bad (blocked). */
export function describeStep(step) {
  const code = String(step.args?.order_code ?? '').toUpperCase()
  const label = STEP[lang][step.tool]?.[step.outcome]?.(code, step.amount) ?? `${step.tool}: ${step.outcome}`
  const tone = step.outcome === 'requested' || step.outcome === 'handed_off' ? 'warn' : step.ok ? 'ok' : 'bad'
  return { label, tone }
}
