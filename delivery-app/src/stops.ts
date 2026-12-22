/** Today's run for one driver of GIAO HÀNG MẪU L, an invented courier. Every name, address and phone is synthetic. */
import type { Point } from './route.ts'

export type Lang = 'vi' | 'en'

export const COMPANY = 'GIAO HÀNG MẪU L'
export const DRIVER = { name: 'Lê Văn Mẫu', vehicle: 'MẪU-01' }
export const DEPOT: Point & { name: string } = { name: 'Kho MẪU Tân Phú', x: 1.2, y: 7.6 }

export interface Stop extends Point {
  id: string
  recipient: string
  phone: string
  address: string
  parcels: number
  /** Cash to collect on delivery, in đồng; 0 if prepaid. */
  cod: number
  note?: { vi: string; en: string }
}

/** In the order the orders came in, which is not a sensible order to drive them. */
export const STOPS: Stop[] = [
  { id: 'L-2301', recipient: 'Nguyễn Thị Mẫu A', phone: '0900 000 101', address: '14 Đường Mẫu 1, P. Mẫu Một', parcels: 1, cod: 350_000, x: 9.4, y: 2.1 },
  { id: 'L-2302', recipient: 'Trần Văn Mẫu B', phone: '0900 000 102', address: '3 Đường Mẫu 4, P. Mẫu Hai', parcels: 2, cod: 0, x: 2.6, y: 4.9 },
  { id: 'L-2303', recipient: 'Phạm Thị Mẫu C', phone: '0900 000 103', address: '88 Đường Mẫu 9, P. Mẫu Ba', parcels: 1, cod: 1_200_000, x: 7.8, y: 6.7, note: { vi: 'Gọi trước 15 phút', en: 'Call 15 minutes ahead' } },
  { id: 'L-2304', recipient: 'Hoàng Văn Mẫu D', phone: '0900 000 104', address: '21 Đường Mẫu 2, P. Mẫu Một', parcels: 3, cod: 0, x: 4.1, y: 1.4 },
  { id: 'L-2305', recipient: 'Võ Thị Mẫu E', phone: '0900 000 105', address: '7 Đường Mẫu 12, P. Mẫu Bốn', parcels: 1, cod: 480_000, x: 10.6, y: 7.9 },
  { id: 'L-2306', recipient: 'Đặng Văn Mẫu G', phone: '0900 000 106', address: '50 Đường Mẫu 6, P. Mẫu Hai', parcels: 1, cod: 0, x: 3.3, y: 7.1, note: { vi: 'Để ở bảo vệ nếu vắng nhà', en: 'Leave with the guard if out' } },
  { id: 'L-2307', recipient: 'Bùi Thị Mẫu H', phone: '0900 000 107', address: '9 Đường Mẫu 10, P. Mẫu Ba', parcels: 2, cod: 260_000, x: 6.9, y: 3.6 },
  { id: 'L-2308', recipient: 'Đỗ Văn Mẫu K', phone: '0900 000 108', address: '102 Đường Mẫu 3, P. Mẫu Một', parcels: 1, cod: 0, x: 5.5, y: 0.8 },
  { id: 'L-2309', recipient: 'Ngô Thị Mẫu M', phone: '0900 000 109', address: '36 Đường Mẫu 11, P. Mẫu Bốn', parcels: 1, cod: 140_000, x: 9.9, y: 5.0 },
  { id: 'L-2310', recipient: 'Lý Văn Mẫu N', phone: '0900 000 110', address: '5 Đường Mẫu 8, P. Mẫu Ba', parcels: 4, cod: 0, x: 5.9, y: 5.8 },
]

/** The map's size in km. */
export const MAP = { width: 12, height: 9 }

/** 1234567 → "1.234.567 ₫" or "1,234,567 ₫". */
export function money(amount: number, lang: Lang): string {
  return `${String(Math.round(amount)).replace(/\B(?=(\d{3})+(?!\d))/g, lang === 'vi' ? '.' : ',')} ₫`
}

/** 38.24 → "38,2 km" or "38.2 km". */
export function km(value: number, lang: Lang): string {
  const text = value.toFixed(1)
  return `${lang === 'vi' ? text.replace('.', ',') : text} km`
}
