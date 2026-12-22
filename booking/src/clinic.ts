/** The invented clinic the demo books for. Change this file to fit another business. */

export interface Service {
  id: string
  name: { vi: string; en: string }
  minutes: number
  price: number
}

export interface Staff {
  id: string
  name: string
  /** Services this person can do. */
  services: string[]
}

export const CLINIC = {
  name: 'PHÒNG KHÁM NHA KHOA MẪU D (DỮ LIỆU MẪU)',
  address: 'Số 1 Đường Mẫu, Quận Mẫu, TP. Hồ Chí Minh',
  /** Vietnam has one time zone and no daylight saving. */
  offset: '+07:00',
  /** Opening hours per weekday (0 = Sunday), as [from, to] pairs in local time. Lunch is the gap. */
  hours: {
    0: [],
    1: [['08:00', '12:00'], ['13:30', '19:00']],
    2: [['08:00', '12:00'], ['13:30', '19:00']],
    3: [['08:00', '12:00'], ['13:30', '19:00']],
    4: [['08:00', '12:00'], ['13:30', '19:00']],
    5: [['08:00', '12:00'], ['13:30', '19:00']],
    6: [['08:00', '12:00']],
  } as Record<number, [string, string][]>,
  /** Public holidays the clinic closes on. */
  closed: ['2027-01-01'],
  /** Slots start every 15 minutes. */
  step: 15,
  /** A booking must be made at least this long before it starts. */
  noticeMinutes: 120,
  /** How far ahead customers can book. */
  days: 14,
}

export const SERVICES: Service[] = [
  { id: 'kham', name: { vi: 'Khám tổng quát', en: 'Check-up' }, minutes: 30, price: 150_000 },
  { id: 'cao-voi', name: { vi: 'Cạo vôi răng', en: 'Scale and polish' }, minutes: 45, price: 300_000 },
  { id: 'tram', name: { vi: 'Trám răng', en: 'Filling' }, minutes: 60, price: 500_000 },
  { id: 'tay-trang', name: { vi: 'Tẩy trắng răng', en: 'Whitening' }, minutes: 90, price: 2_500_000 },
]

export const STAFF: Staff[] = [
  { id: 'bs-a', name: 'BS. Mẫu A', services: ['kham', 'cao-voi', 'tram', 'tay-trang'] },
  { id: 'bs-b', name: 'BS. Mẫu B', services: ['kham', 'cao-voi', 'tram'] },
]
