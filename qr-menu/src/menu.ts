/** The invented restaurant, its menu and its tables. Change this file to fit another restaurant. */
import { createHmac, timingSafeEqual } from 'node:crypto'

export interface Dish {
  id: string
  category: 'main' | 'side' | 'drink'
  name: { vi: string; en: string }
  price: number
}

export const RESTAURANT = { name: 'QUÁN ĂN MẪU E (DỮ LIỆU MẪU)', tables: 12 }

export const MENU: Dish[] = [
  { id: 'pho-bo', category: 'main', name: { vi: 'Phở bò tái', en: 'Rare beef pho' }, price: 65_000 },
  { id: 'bun-cha', category: 'main', name: { vi: 'Bún chả Hà Nội', en: 'Grilled pork with noodles' }, price: 60_000 },
  { id: 'com-tam', category: 'main', name: { vi: 'Cơm tấm sườn', en: 'Broken rice with pork chop' }, price: 55_000 },
  { id: 'mi-xao', category: 'main', name: { vi: 'Mì xào hải sản', en: 'Fried noodles with seafood' }, price: 70_000 },
  { id: 'cha-gio', category: 'side', name: { vi: 'Chả giò (4 cuốn)', en: 'Fried spring rolls (4)' }, price: 45_000 },
  { id: 'goi-cuon', category: 'side', name: { vi: 'Gỏi cuốn (2 cuốn)', en: 'Fresh spring rolls (2)' }, price: 40_000 },
  { id: 'ca-phe', category: 'drink', name: { vi: 'Cà phê sữa đá', en: 'Iced milk coffee' }, price: 25_000 },
  { id: 'tra-da', category: 'drink', name: { vi: 'Trà đá', en: 'Iced tea' }, price: 5_000 },
  { id: 'nuoc-cam', category: 'drink', name: { vi: 'Nước cam vắt', en: 'Fresh orange juice' }, price: 35_000 },
]

export const dishById = (id: string) => MENU.find((dish) => dish.id === id)

/**
 * Each table's QR code carries a key derived from the table number and a server secret. Without it, anyone could
 * order for table 7 by changing the number in the address.
 */
export function tableKey(table: number, secret: string): string {
  return createHmac('sha256', secret).update(`table:${table}`).digest('base64url').slice(0, 12)
}

export function isTableKey(table: number, key: string, secret: string): boolean {
  if (!Number.isInteger(table) || table < 1 || table > RESTAURANT.tables) return false
  const expected = Buffer.from(tableKey(table, secret))
  const given = Buffer.from(key)
  return given.length === expected.length && timingSafeEqual(given, expected)
}

/** An order moves forward only: new → cooking → ready → served. */
export const STATUSES = ['new', 'cooking', 'ready', 'served'] as const
export type Status = (typeof STATUSES)[number]

export function canMove(from: Status, to: Status): boolean {
  return STATUSES.indexOf(to) === STATUSES.indexOf(from) + 1
}
