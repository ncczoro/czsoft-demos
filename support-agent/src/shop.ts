/** The invented shop: its policies and five sample orders, dated relative to today. All data is synthetic. */

export const SHOP = 'CỬA HÀNG GIA DỤNG MẪU G (DỮ LIỆU MẪU)'
export const RETURN_DAYS = 7
export const WARRANTY_MONTHS = 12
export const FREE_SHIPPING_FROM = 500_000

export const POLICIES = {
  return: {
    vi: `Đổi trả trong ${RETURN_DAYS} ngày kể từ ngày nhận hàng, khi hàng lỗi hoặc còn nguyên hộp. Tiền hoàn về đúng cách đã thanh toán trong 3 ngày làm việc sau khi nhân viên duyệt. Quá ${RETURN_DAYS} ngày thì dùng bảo hành.`,
    en: `Returns within ${RETURN_DAYS} days of delivery, for faulty items or items in their original box. Money goes back the way it was paid, within 3 working days after staff approve it. After ${RETURN_DAYS} days, use the warranty.`,
  },
  warranty: {
    vi: `Đồ điện bảo hành ${WARRANTY_MONTHS} tháng. Mang tới cửa hàng hoặc gọi đơn vị vận chuyển đến lấy miễn phí; sửa hoặc đổi trong 7 ngày làm việc.`,
    en: `Electrical goods have a ${WARRANTY_MONTHS}-month warranty. Bring the item to the shop or have the courier collect it for free; repair or replacement within 7 working days.`,
  },
  shipping: {
    vi: `Giao 1 đến 2 ngày trong nội thành Hà Nội và TP.HCM, 2 đến 4 ngày nơi khác. Miễn phí giao hàng cho đơn từ 500.000 ₫; dưới mức đó phí là 30.000 ₫.`,
    en: `Delivery takes 1 to 2 days within Hanoi and Ho Chi Minh City, 2 to 4 days elsewhere. Free delivery for orders from 500,000 VND; below that the fee is 30,000 VND.`,
  },
  payment: {
    vi: 'Nhận thanh toán khi nhận hàng (COD), chuyển khoản qua mã VietQR và thẻ ngân hàng.',
    en: 'Cash on delivery, bank transfer by VietQR code, and bank cards.',
  },
} as const

export type PolicyTopic = keyof typeof POLICIES

export interface SeedOrder {
  code: string
  phone: string
  customer: string
  status: 'processing' | 'shipping' | 'delivered'
  orderedDay: number
  deliveredDay?: number
  etaDay?: number
  payment: 'cod' | 'transfer' | 'card'
  items: { name: string; en: string; price: number; quantity: number }[]
  events: { day: number; vi: string; en: string }[]
  pendingRefund?: { lines: number[]; reason: string }
}

/** Days are relative to today: -3 is three days ago. */
export const ORDERS: SeedOrder[] = [
  {
    code: 'DH1001',
    phone: '0901231234',
    customer: 'Khách mẫu A',
    status: 'shipping',
    orderedDay: -3,
    etaDay: 1,
    payment: 'cod',
    items: [{ name: 'Tai nghe bluetooth thể thao', en: 'Bluetooth sports earphones', price: 590_000, quantity: 1 }],
    events: [
      { day: -2, vi: 'Đã lấy hàng tại kho Hà Nội', en: 'Picked up at the Hanoi warehouse' },
      { day: -1, vi: 'Đến kho trung chuyển Đà Nẵng', en: 'Arrived at the Da Nang hub' },
    ],
  },
  {
    code: 'DH1002',
    phone: '0912345678',
    customer: 'Khách mẫu B',
    status: 'delivered',
    orderedDay: -6,
    deliveredDay: -3,
    payment: 'transfer',
    items: [
      { name: 'Nồi chiên không dầu 5 lít', en: 'Air fryer, 5 litres', price: 1_290_000, quantity: 1 },
      { name: 'Chảo chống dính 28 cm', en: 'Non-stick frying pan, 28 cm', price: 350_000, quantity: 1 },
    ],
    events: [
      { day: -5, vi: 'Đã lấy hàng tại kho Hà Nội', en: 'Picked up at the Hanoi warehouse' },
      { day: -3, vi: 'Giao thành công', en: 'Delivered' },
    ],
  },
  {
    code: 'DH1003',
    phone: '0987659012',
    customer: 'Khách mẫu C',
    status: 'delivered',
    orderedDay: -24,
    deliveredDay: -20,
    payment: 'card',
    items: [{ name: 'Máy sấy tóc 2000W', en: 'Hair dryer, 2000 W', price: 390_000, quantity: 1 }],
    events: [{ day: -20, vi: 'Giao thành công', en: 'Delivered' }],
  },
  {
    code: 'DH1004',
    phone: '0933453456',
    customer: 'Khách mẫu D',
    status: 'processing',
    orderedDay: 0,
    payment: 'cod',
    items: [{ name: 'Quạt đứng 5 cánh', en: 'Standing fan, 5 blades', price: 650_000, quantity: 1 }],
    events: [],
  },
  {
    code: 'DH1005',
    phone: '0977897890',
    customer: 'Khách mẫu E',
    status: 'delivered',
    orderedDay: -5,
    deliveredDay: -2,
    payment: 'transfer',
    items: [{ name: 'Sạc dự phòng 10.000 mAh', en: 'Power bank, 10,000 mAh', price: 390_000, quantity: 2 }],
    events: [{ day: -2, vi: 'Giao thành công', en: 'Delivered' }],
    pendingRefund: { lines: [1], reason: 'Sạc không vào điện' },
  },
]
