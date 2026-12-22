/**
 * Writes the synthetic receipts and their true values.
 *
 * Each receipt is an HTML page that looks like a phone photo of a printed receipt lying on a table: tilted, sometimes
 * blurred, faded, creased, in shadow or grainy. scripts/render-receipts.ts turns the pages into JPEG photos.
 * The true values go to eval/receipts.json (tuning set) and eval/holdout.json (held-out set).
 *
 * Shops, items and cashiers are split between the two sets, so the held-out receipts carry names the prompt was
 * never tuned on. Every shop, address and number is invented, and every receipt says DỮ LIỆU MẪU (sample data).
 * Run: npm run receipts
 */
import { mkdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const root = join(import.meta.dirname, '..')

export type Layout = 'minimart' | 'cafe' | 'restaurant' | 'pharmacy'
export type Payment = 'cash' | 'card' | 'transfer' | 'ewallet'
export interface Line {
  name: string
  qty: number
  unitPrice: number
  amount: number
}
/** What is printed on one receipt, in the shape the reader must return. */
export interface Truth {
  id: string
  file: string
  layout: Layout
  /** The photo effects applied, for the error analysis. */
  photo: string[]
  merchant: string
  /** YYYY-MM-DD */
  date: string
  /** HH:MM, the time the receipt was printed */
  time: string
  number: string
  payment: Payment
  items: Line[]
  subtotal: number
  /** Đồng taken off, 0 when none. */
  discount: number
  /** The VAT amount printed, 0 when none is printed. */
  vat: number
  /** True when the VAT is added on top: total = subtotal − discount + vat. False when prices include it. */
  vatAdded: boolean
  total: number
  /** Set when the receipt's own arithmetic is wrong on purpose (a cashier's mistake); the checks must flag it. */
  printedError?: 'sum' | 'total'
}

/** Small seeded random generator, so the receipts are the same on every run. */
function rng(seed: number) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

type Pool = 'tune' | 'hold'
type Item = [name: string, price: number, unit?: string]

const SHOPS: Record<Layout, Record<Pool, { name: string; address: string }[]>> = {
  minimart: {
    tune: [
      { name: 'TẠP HÓA MẪU AN BÌNH', address: '12 Đường Mẫu 3, P. Mẫu Một' },
      { name: 'CỬA HÀNG TIỆN LỢI MẪU 24H', address: '45A Đường Mẫu 7, P. Mẫu Hai' },
    ],
    hold: [
      { name: 'SIÊU THỊ MINI MẪU HÒA AN', address: '8 Đường Mẫu 11, P. Mẫu Ba' },
      { name: 'TẠP HÓA MẪU CÔ BA', address: '230 Đường Mẫu 2, P. Mẫu Bốn' },
    ],
  },
  cafe: {
    tune: [
      { name: 'MẪU COFFEE - CN 1', address: '3 Đường Mẫu 5, P. Mẫu Một' },
      { name: 'CÀ PHÊ MẪU GÓC PHỐ', address: '77 Đường Mẫu 9, P. Mẫu Năm' },
    ],
    hold: [
      { name: 'MẪU TEA & COFFEE', address: '19 Đường Mẫu 4, P. Mẫu Sáu' },
      { name: 'CÀ PHÊ MẪU SÂN THƯỢNG', address: '102 Đường Mẫu 8, P. Mẫu Hai' },
    ],
  },
  restaurant: {
    tune: [
      { name: 'NHÀ HÀNG MẪU HƯƠNG QUÊ', address: '56 Đường Mẫu 1, P. Mẫu Bảy' },
      { name: 'QUÁN NƯỚNG MẪU BẾP LỬA', address: '14 Đường Mẫu 6, P. Mẫu Ba' },
    ],
    hold: [
      { name: 'NHÀ HÀNG MẪU BIỂN XANH', address: '201 Đường Mẫu 10, P. Mẫu Tám' },
      { name: 'QUÁN LẨU MẪU PHỐ CŨ', address: '9 Đường Mẫu 12, P. Mẫu Một' },
    ],
  },
  pharmacy: {
    tune: [
      { name: 'NHÀ THUỐC MẪU SỐ 7', address: '31 Đường Mẫu 3, P. Mẫu Chín' },
      { name: 'QUẦY THUỐC MẪU TÂM AN', address: '88 Đường Mẫu 5, P. Mẫu Mười' },
    ],
    hold: [
      { name: 'NHÀ THUỐC MẪU SỐ 12', address: '140 Đường Mẫu 7, P. Mẫu Bốn' },
      { name: 'QUẦY THUỐC MẪU BÌNH MINH', address: '6 Đường Mẫu 1, P. Mẫu Sáu' },
    ],
  },
}

/** Items alternate between the pools: even positions are for tuning, odd ones are held out. */
const ITEMS: Record<Layout, Item[]> = {
  minimart: [
    ['Mì gói tôm chua cay', 4500],
    ['Nước suối 500ml', 6000],
    ['Sữa tươi ít đường 1L', 33500],
    ['Bánh quy bơ hộp', 42000],
    ['Dầu ăn 1L', 52000],
    ['Nước mắm 500ml', 38000],
    ['Trứng gà vỉ 10', 32000],
    ['Gạo thơm 5kg', 115000],
    ['Khăn giấy hộp', 18000],
    ['Kem đánh răng 180g', 29500],
    ['Nước ngọt lon 330ml', 10500],
    ['Cà phê hòa tan hộp', 56000],
    ['Xà phòng tắm 500g', 64000],
    ['Đường trắng 1kg', 24000],
    ['Bột giặt 800g', 41000],
    ['Bánh mì sandwich', 22000],
    ['Sữa chua lốc 4', 27000],
    ['Nước rửa chén 750ml', 31500],
  ],
  cafe: [
    ['Cà phê đen đá', 25000],
    ['Cà phê sữa đá', 29000],
    ['Bạc xỉu', 32000],
    ['Trà đào cam sả', 45000],
    ['Sinh tố bơ', 49000],
    ['Nước cam ép', 42000],
    ['Trà sữa trân châu', 39000],
    ['Matcha đá xay', 55000],
    ['Bánh mì que', 15000],
    ['Bánh sừng bò', 35000],
    ['Cacao nóng', 38000],
    ['Trà chanh', 20000],
    ['Cà phê muối', 35000],
    ['Sữa chua đá', 30000],
    ['Bánh flan', 18000],
    ['Nước ép dưa hấu', 40000],
  ],
  restaurant: [
    ['Gỏi cuốn tôm thịt', 65000, 'Phần'],
    ['Cơm chiên hải sản', 95000, 'Đĩa'],
    ['Lẩu thái hải sản', 289000, 'Nồi'],
    ['Rau muống xào tỏi', 55000, 'Đĩa'],
    ['Gà nướng muối ớt', 185000, 'Con'],
    ['Bò lúc lắc', 165000, 'Đĩa'],
    ['Canh chua cá lóc', 120000, 'Tô'],
    ['Mực chiên giòn', 145000, 'Đĩa'],
    ['Bia lon', 25000, 'Lon'],
    ['Nước ngọt', 20000, 'Lon'],
    ['Đậu hũ chiên sả', 60000, 'Đĩa'],
    ['Cá kho tộ', 135000, 'Nồi'],
    ['Cơm trắng', 10000, 'Chén'],
    ['Nước suối', 12000, 'Chai'],
    ['Sườn nướng', 155000, 'Phần'],
    ['Khoai tây chiên', 45000, 'Đĩa'],
    ['Trà đá', 5000, 'Ly'],
    ['Lẩu nấm', 249000, 'Nồi'],
  ],
  pharmacy: [
    ['Paracetamol 500mg', 5000, 'Vỉ'],
    ['Vitamin C 500mg', 45000, 'Hộp'],
    ['Nước muối sinh lý 0,9%', 6000, 'Chai'],
    ['Khẩu trang y tế', 35000, 'Hộp'],
    ['Băng cá nhân', 22000, 'Hộp'],
    ['Siro ho thảo dược', 68000, 'Chai'],
    ['Oresol', 3500, 'Gói'],
    ['Men vi sinh', 120000, 'Hộp'],
    ['Dầu gió', 28000, 'Chai'],
    ['Cồn 70 độ 500ml', 25000, 'Chai'],
    ['Thuốc nhỏ mắt', 42000, 'Lọ'],
    ['Kẽm bổ sung', 95000, 'Hộp'],
    ['Nhiệt kế điện tử', 85000, 'Cái'],
    ['Bông y tế 100g', 18000, 'Gói'],
    ['Gạc vô trùng', 8000, 'Gói'],
    ['Viên ngậm họng', 32000, 'Hộp'],
  ],
}

const CASHIERS: Record<Pool, string[]> = { tune: ['NV01', 'NV03', 'Lan', 'Minh'], hold: ['NV02', 'NV05', 'Hà', 'Tuấn'] }
const EFFECTS = ['perspective', 'blur', 'fade', 'shadow', 'crumple', 'noise'] as const
const TABLES = ['#8a6a4f', '#5f4a3a', '#7d7f80', '#3f5246', '#a08a72']

const dot = (n: number) => n.toLocaleString('de-DE')
const comma = (n: number) => n.toLocaleString('en-US')
const two = (n: number) => String(n).padStart(2, '0')
const esc = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;')

const DIGITS = ['không', 'một', 'hai', 'ba', 'bốn', 'năm', 'sáu', 'bảy', 'tám', 'chín']
function triple(n: number, full: boolean): string {
  const [h, t, u] = [Math.floor(n / 100), Math.floor((n % 100) / 10), n % 10]
  const out: string[] = []
  if (full || h > 0) out.push(DIGITS[h], 'trăm')
  if (t === 0 && u > 0 && (full || h > 0)) out.push('linh')
  if (t === 1) out.push('mười')
  if (t > 1) out.push(DIGITS[t], 'mươi')
  if (u > 0) out.push(u === 1 && t > 1 ? 'mốt' : u === 5 && t > 0 ? 'lăm' : u === 4 && t > 1 ? 'tư' : DIGITS[u])
  return out.join(' ')
}
/** Vietnamese amount in words, as printed under a restaurant bill: 1250000 → "Một triệu hai trăm năm mươi nghìn đồng". */
export function inWords(n: number): string {
  const units = ['', 'nghìn', 'triệu', 'tỷ']
  const groups: number[] = []
  for (let rest = n; rest > 0; rest = Math.floor(rest / 1000)) groups.push(rest % 1000)
  const parts: string[] = []
  for (let i = groups.length - 1; i >= 0; i--) {
    if (groups[i] === 0) continue
    parts.push(triple(groups[i], i < groups.length - 1), units[i])
  }
  const text = `${parts.join(' ').replace(/\s+/g, ' ').trim()} đồng`
  return text[0].toUpperCase() + text.slice(1)
}

interface Draft extends Truth {
  shop: { name: string; address: string }
  cashier: string
  units: string[]
  timeIn: string
  seconds: string
  given: number
  card: string
  table: number
  discountLabel: string
  vatRate: number
  vatShown: 'added' | 'included' | 'note' | 'none'
}

function draft(random: () => number, pool: Pool, layout: Layout, index: number, printedError?: Truth['printedError']): Draft {
  const pick = <T>(list: readonly T[]): T => list[Math.floor(random() * list.length)]
  const int = (min: number, max: number) => min + Math.floor(random() * (max - min + 1))
  const items = ITEMS[layout].filter((_, i) => i % 2 === (pool === 'tune' ? 0 : 1))

  const count = layout === 'cafe' ? int(2, 5) : layout === 'restaurant' ? int(3, 7) : int(2, 6)
  const chosen = [...items].sort(() => random() - 0.5).slice(0, count)
  const markup = pick([0.9, 1, 1, 1.1])
  const lines: Line[] = chosen.map(([name, price]) => {
    const unitPrice = Math.round((price * markup) / 500) * 500
    const qty = layout === 'restaurant' && unitPrice < 30000 ? int(2, 6) : layout === 'pharmacy' ? int(1, 3) : int(1, 4)
    return { name, qty, unitPrice, amount: qty * unitPrice }
  })
  const sum = lines.reduce((s, l) => s + l.amount, 0)

  let discount = 0
  let discountLabel = ''
  if (random() < 0.4) {
    if (random() < 0.5) {
      const pct = pick([5, 10, 15])
      discount = Math.round((sum * pct) / 100 / 1000) * 1000
      discountLabel = `${pct}%`
    } else {
      const fixed = [5000, 10000, 20000].filter((d) => d < sum / 3)
      discount = fixed.length ? pick(fixed) : 0
    }
  }
  const base = sum - discount
  const vatShown: Draft['vatShown'] =
    layout === 'restaurant'
      ? random() < 0.7 ? 'added' : 'none'
      : layout === 'cafe'
        ? random() < 0.4 ? 'added' : random() < 0.5 ? 'note' : 'none'
        : layout === 'pharmacy'
          ? random() < 0.5 ? 'included' : 'note'
          : random() < 0.2 ? 'added' : random() < 0.5 ? 'note' : 'none'
  const vatRate = layout === 'pharmacy' ? 5 : layout === 'restaurant' ? pick([8, 10]) : 8
  const vat = vatShown === 'added' ? Math.round((base * vatRate) / 100) : vatShown === 'included' ? Math.round((base * vatRate) / (100 + vatRate)) : 0
  const total = base + (vatShown === 'added' ? vat : 0)

  const day = new Date(Date.UTC(2026, 8, 1) + int(0, 110) * 86400000)
  const hour = layout === 'restaurant' ? int(11, 21) : int(7, 21)
  const minute = int(0, 59)
  const inMinutes = hour * 60 + minute - int(35, 110)
  const payment = pick<Payment>(['cash', 'cash', 'card', 'transfer', 'ewallet'])
  const pre = { tune: 'T', hold: 'H' }[pool]
  const number =
    layout === 'minimart'
      ? `HD${String(int(1000, 99999)).padStart(6, '0')}`
      : layout === 'cafe'
        ? `${two(day.getUTCMonth() + 1)}${two(day.getUTCDate())}-${String(int(1, 400)).padStart(4, '0')}`
        : layout === 'restaurant'
          ? String(int(100, 9999)).padStart(6, '0')
          : `NT26-${int(10000, 99999)}`

  const truth: Draft = {
    id: `${pre}${two(index + 1)}`,
    file: `receipts/${pool === 'tune' ? 'tuning' : 'holdout'}/${two(index + 1)}.jpg`,
    layout,
    photo: ['rotate', ...[...EFFECTS].sort(() => random() - 0.5).slice(0, int(1, 2))].sort(),
    merchant: '',
    date: day.toISOString().slice(0, 10),
    time: `${two(hour)}:${two(minute)}`,
    number,
    payment,
    items: lines,
    subtotal: sum,
    discount,
    vat,
    vatAdded: vatShown === 'added',
    total,
    shop: pick(SHOPS[layout][pool]),
    cashier: pick(CASHIERS[pool]),
    units: chosen.map((c) => c[2] ?? ''),
    timeIn: `${two(Math.floor(inMinutes / 60))}:${two(inMinutes % 60)}`,
    seconds: two(int(0, 59)),
    given: 0,
    card: String(int(1000, 9999)),
    table: int(1, 24),
    discountLabel,
    vatRate,
    vatShown,
  }
  truth.merchant = truth.shop.name
  if (printedError === 'sum') truth.subtotal += 10000
  if (printedError === 'total') truth.total -= 9000
  if (printedError) {
    truth.printedError = printedError
    truth.total = printedError === 'sum' ? truth.total + 10000 : truth.total
  }
  const note = [50000, 100000, 200000, 500000].find((n) => n >= truth.total)
  truth.given = note ?? Math.ceil(truth.total / 500000) * 500000
  return truth
}

const PAY_VI: Record<Payment, string> = { cash: 'Tiền mặt', card: 'Thẻ', transfer: 'Chuyển khoản', ewallet: 'Ví điện tử' }
const PAY_EN: Record<Payment, string> = { cash: 'Cash', card: 'Card', transfer: 'Bank transfer (QR)', ewallet: 'E-wallet' }

const row = (left: string, right: string, cls = '') => `<div class="row ${cls}"><span>${left}</span><span>${right}</span></div>`

function minimart(r: Draft): string {
  const d = r.date.split('-').reverse().join('/')
  return [
    `<div class="c b big">${esc(r.merchant)}</div>`,
    `<div class="c">${esc(r.shop.address)}</div>`,
    `<div class="c b">${r.table % 2 ? 'HÓA ĐƠN BÁN LẺ' : 'PHIẾU TÍNH TIỀN'}</div><hr>`,
    `<div>Số: ${r.number}</div>`,
    `<div>Ngày: ${d} ${r.table % 3 ? r.time : `- ${r.time}:${r.seconds}`}</div>`,
    `<div>Thu ngân: ${r.cashier}</div><hr>`,
    row('SL x Đơn giá', 'T.Tiền', 'th'),
    ...r.items.map((l) => `<div>${esc(l.name)}</div>${row(`&nbsp;&nbsp;${l.qty} x ${dot(l.unitPrice)}`, dot(l.amount))}`),
    '<hr>',
    row(`Tổng tiền hàng (${r.items.reduce((s, l) => s + l.qty, 0)} SP)`, dot(r.subtotal)),
    r.discount ? row(`Giảm giá${r.discountLabel ? ` ${r.discountLabel}` : ''}`, `-${dot(r.discount)}`) : '',
    r.vatShown === 'added' ? row(`VAT ${r.vatRate}%`, dot(r.vat)) : '',
    row('THANH TOÁN', dot(r.total), 'b big'),
    payBlock(r, 'vi', dot),
    '<hr>',
    r.vatShown === 'note' ? '<div class="c">Giá đã bao gồm VAT</div>' : '',
    '<div class="c">Cảm ơn quý khách, hẹn gặp lại!</div>',
    '<div class="c small">*** DỮ LIỆU MẪU - KHÔNG CÓ GIÁ TRỊ ***</div>',
  ].join('\n')
}

function cafe(r: Draft): string {
  const d = r.date.split('-').reverse().join(r.table % 2 ? '/' : '-')
  return [
    `<div class="c b big">${esc(r.merchant)}</div>`,
    `<div class="c small">${esc(r.shop.address)}</div>`,
    '<div class="c b">RECEIPT</div>',
    row(`Bill: ${r.number}`, `Table: ${r.table}`),
    row(`Date: ${d}`, `Time: ${r.time}`),
    `<div>Cashier: ${r.cashier}</div><hr>`,
    `<div class="row th"><span class="grow">Item</span><span class="qty">Qty</span><span class="amt">Amount</span></div>`,
    ...r.items.map(
      (l) =>
        `<div class="row"><span class="grow">${esc(l.name)}<br><span class="small">@${comma(l.unitPrice)}</span></span><span class="qty">${l.qty}</span><span class="amt">${comma(l.amount)}</span></div>`,
    ),
    '<hr>',
    row('Sub total', comma(r.subtotal)),
    r.discount ? row(`Discount${r.discountLabel ? ` ${r.discountLabel}` : ''}`, `-${comma(r.discount)}`) : '',
    r.vatShown === 'added' ? row(`VAT ${r.vatRate}%`, comma(r.vat)) : '',
    row('TOTAL', comma(r.total), 'b big'),
    payBlock(r, 'en', comma),
    '<hr>',
    r.vatShown === 'note' ? '<div class="c small">Prices include VAT</div>' : '',
    '<div class="c">Thank you! See you again</div>',
    '<div class="c small">SAMPLE DATA - DỮ LIỆU MẪU</div>',
  ].join('\n')
}

function restaurant(r: Draft): string {
  const [y, m, d] = r.date.split('-')
  return [
    `<div class="c b big">${esc(r.merchant)}</div>`,
    `<div class="c">${esc(r.shop.address)}</div>`,
    '<div class="c b title">PHIẾU THANH TOÁN</div>',
    row(`Số: ${r.number}`, `Bàn: ${r.table}`),
    row(`Giờ vào: ${r.timeIn}`, `Giờ ra: ${r.time}`),
    `<div>Ngày ${d} tháng ${m} năm ${y}</div>`,
    '<table><tr><th>STT</th><th class="l">Tên món</th><th>ĐVT</th><th>SL</th><th>Đơn giá</th><th>Thành tiền</th></tr>',
    ...r.items.map(
      (l, i) =>
        `<tr><td>${i + 1}</td><td class="l">${esc(l.name)}</td><td>${r.units[i]}</td><td>${l.qty}</td><td class="n">${dot(l.unitPrice)}</td><td class="n">${dot(l.amount)}</td></tr>`,
    ),
    '</table>',
    '<div class="sums">',
    row('Cộng tiền hàng:', dot(r.subtotal)),
    r.discount ? row(`Chiết khấu${r.discountLabel ? ` (${r.discountLabel})` : ''}:`, dot(r.discount)) : '',
    r.vatShown === 'added' ? row(`Thuế GTGT (${r.vatRate}%):`, dot(r.vat)) : '',
    row('Tổng thanh toán:', `${dot(r.total)} đ`, 'b big'),
    '</div>',
    `<div><i>Bằng chữ: ${inWords(r.total)}</i></div>`,
    `<div>Hình thức thanh toán: ${PAY_VI[r.payment]}${r.payment === 'card' ? ` ****${r.card}` : ''}</div>`,
    row('<b>Thu ngân</b>', '<b>Khách hàng</b>', 'sign'),
    row(r.cashier, '', 'sign'),
    '<div class="c small">Phiếu này không phải hóa đơn GTGT - DỮ LIỆU MẪU</div>',
  ].join('\n')
}

function pharmacy(r: Draft): string {
  return [
    `<div class="c b big">${esc(r.merchant)}</div>`,
    `<div class="c small">${esc(r.shop.address)}</div>`,
    '<div class="c b">HÓA ĐƠN BÁN HÀNG</div>',
    `<div>Mã HĐ: ${r.number}</div>`,
    `<div>Thời gian: ${r.date} ${r.time}:${r.seconds}</div>`,
    `<div>Dược sĩ: ${r.cashier}</div>`,
    '<table><tr><th class="l">Tên thuốc</th><th>ĐVT</th><th>SL</th><th>Đơn giá</th><th>T.Tiền</th></tr>',
    ...r.items.map(
      (l, i) =>
        `<tr><td class="l">${esc(l.name)}</td><td>${r.units[i]}</td><td>${l.qty}</td><td class="n">${dot(l.unitPrice)}</td><td class="n">${dot(l.amount)}</td></tr>`,
    ),
    '</table><hr>',
    row('Tổng tiền hàng:', `${dot(r.subtotal)}đ`),
    r.discount ? row(`Giảm giá${r.discountLabel ? ` ${r.discountLabel}` : ''}:`, `${dot(r.discount)}đ`) : '',
    row('Khách cần trả:', `${dot(r.total)}đ`, 'b big'),
    r.vatShown === 'included' ? row(`<i>Trong đó thuế GTGT (${r.vatRate}%):</i>`, `<i>${dot(r.vat)}đ</i>`) : '',
    payBlock(r, 'vi', (n) => `${dot(n)}đ`),
    '<hr>',
    r.vatShown === 'note' ? '<div class="c small">Giá đã bao gồm thuế GTGT</div>' : '',
    '<div class="c">Chúc quý khách mau khỏe!</div>',
    '<div class="c small">DỮ LIỆU MẪU - KHÔNG CÓ GIÁ TRỊ</div>',
  ].join('\n')
}

function payBlock(r: Draft, lang: 'vi' | 'en', money: (n: number) => string): string {
  if (r.payment === 'cash') {
    return lang === 'vi'
      ? row('Tiền khách đưa', money(r.given)) + row('Tiền thừa', money(r.given - r.total))
      : row('Cash received', money(r.given)) + row('Change', money(r.given - r.total))
  }
  const label = lang === 'vi' ? PAY_VI[r.payment] : PAY_EN[r.payment]
  return row(`${label}${r.payment === 'card' ? ` ****${r.card}` : ''}`, money(r.total))
}

const STYLE: Record<Layout, string> = {
  minimart: '.paper{width:300px;font:13px/1.45 "Courier New",monospace}',
  cafe: '.paper{width:250px;font:12px/1.4 Helvetica,Arial,sans-serif}.grow{flex:1}.qty{width:28px;text-align:center}.amt{width:62px;text-align:right}',
  restaurant:
    '.paper{width:470px;font:13px/1.5 Arial,sans-serif;padding:24px 26px}.title{font-size:16px;margin:8px 0}table{width:100%;border-collapse:collapse;margin:8px 0}th,td{border:1px solid #444;padding:3px 5px;text-align:center}.l{text-align:left}.n{text-align:right}.sums{margin-left:45%}.sign{margin-top:6px;padding:0 30px}',
  pharmacy:
    '.paper{width:310px;font:12px/1.4 Arial,sans-serif}table{width:100%;border-collapse:collapse;margin:6px 0;font-size:11px}th{border-bottom:1px solid #444}td,th{padding:2px 2px;text-align:center}.l{text-align:left}.n{text-align:right}',
}

/** The receipt inside a "photo": a table, a tilt and the chosen effects. */
function page(r: Draft, body: string, random: () => number): string {
  const has = (e: string) => r.photo.includes(e)
  const tilt = ((random() < 0.5 ? -1 : 1) * (0.6 + random() * 3.2)).toFixed(1)
  const transform = [
    has('perspective') ? `perspective(900px) rotateX(${(5 + random() * 6).toFixed(1)}deg) rotateY(${(random() * 10 - 5).toFixed(1)}deg)` : '',
    `rotate(${tilt}deg)`,
  ].join(' ')
  const filters = [has('blur') ? `blur(${(0.5 + random() * 0.45).toFixed(2)}px)` : '', has('crumple') ? 'url(#crumple)' : '']
  const ink = has('fade') ? '#6b6b6b' : '#1f1f1f'
  const table = TABLES[Math.floor(random() * TABLES.length)]
  return `<!doctype html>
<html lang="vi">
<head>
<meta charset="utf-8">
<meta name="robots" content="noindex">
<title>${r.id} · ${esc(r.merchant)} (DỮ LIỆU MẪU)</title>
<style>
body{margin:0}
.scene{display:inline-block;padding:46px 40px;background:radial-gradient(circle at 30% 20%,rgba(255,255,255,.18),rgba(0,0,0,.25)),${table};overflow:hidden;position:relative}
.paper{position:relative;background:#f6f4ee;color:${ink};padding:18px 16px;box-shadow:0 10px 24px rgba(0,0,0,.45);transform:${transform};filter:${filters.join(' ') || 'none'}}
.c{text-align:center}.b{font-weight:700}.big{font-size:1.12em}.small{font-size:.85em}.th{font-weight:700;border-bottom:1px solid #999}
.row{display:flex;justify-content:space-between;gap:8px}
hr{border:0;border-top:1px dashed #666;margin:6px 0}
.shade{position:absolute;inset:0;pointer-events:none;background:linear-gradient(${Math.floor(90 + random() * 60)}deg,rgba(0,0,0,.34) 0,rgba(0,0,0,.26) 32%,transparent 58%)}
.fade{position:absolute;inset:0;pointer-events:none;background:linear-gradient(180deg,transparent 25%,rgba(246,244,238,.6) ${Math.floor(45 + random() * 20)}%,transparent 85%)}
.grain{position:absolute;inset:0;width:100%;height:100%;opacity:.22;mix-blend-mode:multiply;pointer-events:none}
${STYLE[r.layout]}
</style>
</head>
<body>
<svg width="0" height="0" style="position:absolute"><filter id="crumple"><feTurbulence type="fractalNoise" baseFrequency="0.015" numOctaves="2" seed="${Math.floor(random() * 100)}"/><feDisplacementMap in="SourceGraphic" scale="5"/></filter></svg>
<div class="scene">
<div class="paper">
${body}
${has('shadow') ? '<div class="shade"></div>' : ''}
${has('fade') ? '<div class="fade"></div>' : ''}
</div>
${has('noise') ? '<svg class="grain"><filter id="g"><feTurbulence type="fractalNoise" baseFrequency=".85" numOctaves="2"/><feColorMatrix type="saturate" values="0"/></filter><rect width="100%" height="100%" filter="url(#g)"/></svg>' : ''}
</div>
</body>
</html>
`
}

const RENDER: Record<Layout, (r: Draft) => string> = { minimart, cafe, restaurant, pharmacy }
const ORDER: Layout[] = ['minimart', 'cafe', 'restaurant', 'pharmacy']

export function makeSet(pool: Pool, count: number, seed: number, errorAt: number, errorKind: Truth['printedError']) {
  const random = rng(seed)
  const out: { truth: Truth; html: string }[] = []
  for (let i = 0; i < count; i++) {
    const layout = ORDER[i % ORDER.length]
    const r = draft(random, pool, layout, i, i === errorAt ? errorKind : undefined)
    const html = page(r, RENDER[layout](r), random)
    const { shop, cashier, units, timeIn, seconds, given, card, table, discountLabel, vatRate, vatShown, ...truth } = r
    out.push({ truth, html })
  }
  return out
}

if (import.meta.main) {
  for (const [pool, dir, file, count, seed, errorAt, kind] of [
    ['tune', 'tuning', 'receipts.json', 16, 20261, 6, 'sum'],
    ['hold', 'holdout', 'holdout.json', 10, 90417, 4, 'total'],
  ] as const) {
    const set = makeSet(pool, count, seed, errorAt, kind)
    mkdirSync(join(root, 'receipts', dir), { recursive: true })
    set.forEach(({ truth, html }) => writeFileSync(join(root, truth.file.replace('.jpg', '.html')), html))
    writeFileSync(join(root, 'eval', file), JSON.stringify(set.map((s) => s.truth), null, 2) + '\n')
    console.log(`${dir}: ${set.length} receipts`)
  }
}
