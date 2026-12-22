/** The invented coffee chain, its member and its rewards. All names are synthetic. */

export type Lang = 'vi' | 'en'
export type Text = Record<Lang, string>

export const BRAND = 'CÀ PHÊ MẪU K'
export const SAMPLE = 'DỮ LIỆU MẪU'

export const MEMBER = {
  id: 'K000123',
  name: 'Trần Thị Mẫu',
  /** Shared by the phone and the chain's server. A real app receives it at sign-in and keeps it in secure storage. */
  secret: 'demo-secret-K000123-do-not-reuse',
}

export const STORES = ['CÀ PHÊ MẪU K · Quận 1', 'CÀ PHÊ MẪU K · Quận 3', 'CÀ PHÊ MẪU K · Thủ Đức']

export interface Reward {
  id: string
  cost: number
  name: Text
}

export const REWARDS: Reward[] = [
  { id: 'croissant', cost: 40, name: { vi: 'Bánh sừng bò', en: 'Croissant' } },
  { id: 'iced-milk-coffee', cost: 60, name: { vi: 'Cà phê sữa đá', en: 'Iced milk coffee' } },
  { id: 'peach-tea', cost: 80, name: { vi: 'Trà đào cam sả', en: 'Peach, orange and lemongrass tea' } },
  { id: 'voucher-50k', cost: 150, name: { vi: 'Phiếu giảm 50.000 ₫', en: '50,000 ₫ off' } },
  { id: 'tumbler', cost: 400, name: { vi: 'Ly giữ nhiệt', en: 'Insulated tumbler' } },
]

export const rewardById = (id: string) => REWARDS.find((r) => r.id === id)

/** 85000 → "85.000 ₫" in Vietnamese, "85,000 ₫" in English. */
export function money(amount: number, lang: Lang): string {
  const digits = String(Math.round(amount)).replace(/\B(?=(\d{3})+(?!\d))/g, lang === 'vi' ? '.' : ',')
  return `${digits} ₫`
}

/** dd/mm/yyyy in Vietnam time (UTC+7), whatever the phone's time zone. */
export function day(t: number | string): string {
  const d = new Date((typeof t === 'string' ? Date.parse(t) : t) + 7 * 3_600_000)
  const two = (n: number) => String(n).padStart(2, '0')
  return `${two(d.getUTCDate())}/${two(d.getUTCMonth() + 1)}/${d.getUTCFullYear()}`
}
