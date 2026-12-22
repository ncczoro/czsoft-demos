/**
 * Writes the synthetic contracts in contracts/ and their true values in eval/.
 * Each clause has several wordings. Tuning contracts use one pool of wordings and held-out contracts use another,
 * so the held-out set tests wordings the prompt was never tuned on. Run: npm run contracts
 */
import { mkdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import type { Fields } from '../src/fields.ts'

const root = join(import.meta.dirname, '..')

/** Small seeded random generator, so the contracts are the same on every run. */
function rng(seed: number) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

const UNITS = ['không', 'một', 'hai', 'ba', 'bốn', 'năm', 'sáu', 'bảy', 'tám', 'chín']
/** Vietnamese number words for 0 to 100: 30 → "ba mươi", 15 → "mười lăm", 21 → "hai mươi mốt". */
export function words(n: number): string {
  if (n === 100) return 'một trăm'
  if (n < 10) return UNITS[n]
  const tens = Math.floor(n / 10)
  const unit = n % 10
  const head = tens === 1 ? 'mười' : `${UNITS[tens]} mươi`
  if (unit === 0) return head
  const tail = unit === 5 ? 'lăm' : unit === 1 && tens > 1 ? 'mốt' : unit === 4 && tens > 1 ? 'tư' : UNITS[unit]
  return `${head} ${tail}`
}
const money = (n: number) => n.toLocaleString('vi-VN')
const decimal = (n: number) => String(n).replace('.', ',')

type Pool = 'tune' | 'hold'
type Variant<T> = (value: T) => string

interface Spec extends Fields {
  type: string
  scope: string
  city: string
  sign: string
}

const VALUE: Record<Pool, Variant<{ v: number; vat: boolean | null }>[]> = {
  tune: [
    ({ v, vat }) => `Tổng giá trị hợp đồng là ${money(v)} đồng${vat === true ? ' (đã bao gồm thuế GTGT)' : vat === false ? ' (chưa bao gồm thuế GTGT)' : ''}.`,
    ({ v, vat }) => `Giá trị hợp đồng: ${money(v)} VNĐ${vat === true ? ', đã gồm VAT' : vat === false ? ', chưa gồm VAT 10%' : ''}.`,
    ({ v, vat }) => `Bên A trả cho Bên B tổng cộng ${decimal(v / 1e6)} triệu đồng${vat === true ? ', bao gồm thuế giá trị gia tăng' : vat === false ? ', chưa tính thuế giá trị gia tăng' : ''}.`,
  ],
  hold: [
    ({ v, vat }) => `Giá trị hợp đồng ${vat === true ? '(đã gồm VAT) ' : vat === false ? '(chưa gồm VAT) ' : ''}là ${decimal(v / 1e9)} tỷ đồng.`,
    ({ v, vat }) =>
      `| Hạng mục | Thành tiền (đồng) |\n| --- | --- |\n| Hàng hoá và dịch vụ theo Phụ lục 1 | ${money(Math.round(v * 0.8))} |\n| Lắp đặt, đào tạo | ${money(v - Math.round(v * 0.8))} |\n| **Tổng cộng${vat === true ? ' (đã gồm VAT)' : vat === false ? ' (chưa gồm VAT)' : ''}** | **${money(v)}** |`,
  ],
}

const PAYMENT: Record<Pool, Variant<number>[]> = {
  tune: [
    (d) => `Bên A thanh toán trong vòng ${d} ngày kể từ ngày nhận được hoá đơn hợp lệ.`,
    (d) => `Thời hạn thanh toán: ${d} ngày sau khi hai bên ký biên bản nghiệm thu.`,
    (d) => `Bên A thanh toán phần còn lại trong vòng ${words(d)} (${d}) ngày kể từ ngày nghiệm thu.`,
  ],
  hold: [
    (d) => `Hạn chót thanh toán là ngày thứ ${d} tính từ ngày Bên B xuất hoá đơn.`,
    (d) => `Payment is due ${d} days after Party A receives a valid invoice.`,
  ],
}
const NO_PAYMENT_DAYS = 'Bên A thanh toán theo từng đợt do hai bên thống nhất bằng văn bản cho mỗi đơn hàng.'
const INVOICE_DISTRACTOR = 'Bên B xuất hoá đơn GTGT trong vòng 5 ngày làm việc sau khi nghiệm thu.'

const DEPOSIT: Record<Pool, Variant<{ p: number; v: number }>[]> = {
  tune: [
    ({ p }) => `Bên A tạm ứng ${p}% giá trị hợp đồng trong vòng 5 ngày kể từ ngày ký.`,
    ({ p, v }) => `Bên A đặt cọc ${p}% giá trị hợp đồng, tương đương ${money((v * p) / 100)} đồng.`,
  ],
  hold: [({ p }) => `Khoản tạm ứng bằng ${words(p)} phần trăm giá trị hợp đồng được chuyển ngay sau khi ký.`],
}

const DURATION: Record<Pool, Variant<number>[]> = {
  tune: [(m) => `Hợp đồng có thời hạn ${m} tháng kể từ ngày ký.`, (m) => `Thời hạn thực hiện hợp đồng: ${words(m)} (${m}) tháng.`],
  hold: [
    (m) => {
      const end = new Date(Date.UTC(2027, 1 + m, 0))
      return `Hợp đồng có hiệu lực từ ngày 01/02/2027 đến hết ngày ${String(end.getUTCDate()).padStart(2, '0')}/${String(end.getUTCMonth() + 1).padStart(2, '0')}/${end.getUTCFullYear()}.`
    },
    (m) => (m % 12 === 0 ? `Thời hạn hợp đồng là ${words(m / 12)} năm.` : `Hợp đồng kéo dài ${m} tháng tính từ ngày hai bên ký.`),
  ],
}
const NO_DURATION = 'Bên B giao toàn bộ hàng hoá trong vòng 15 ngày kể từ ngày ký hợp đồng.'

const RENEWAL: Record<Pool, { yes: Variant<number>[]; no: string[]; notice: Variant<number>[] }> = {
  tune: {
    yes: [
      (n) => `Hết thời hạn, hợp đồng tự động gia hạn thêm 12 tháng nếu không bên nào thông báo chấm dứt bằng văn bản trước ${n} ngày.`,
      (n) => `Hợp đồng được tự động gia hạn theo từng năm. Bên muốn chấm dứt phải báo cho bên kia trước ít nhất ${n} ngày.`,
    ],
    no: ['Hợp đồng không tự động gia hạn.', 'Khi hết hạn, hai bên có thể ký phụ lục để gia hạn hợp đồng.'],
    notice: [(n) => `Mỗi bên có quyền đơn phương chấm dứt hợp đồng nếu thông báo bằng văn bản cho bên kia trước ${n} ngày.`],
  },
  hold: {
    yes: [
      (n) => `Nếu không có thông báo ngược lại trước ${words(n)} (${n}) ngày, thời hạn hợp đồng mặc nhiên được kéo dài thêm một kỳ tương đương.`,
    ],
    no: ['Việc gia hạn (nếu có) do hai bên thoả thuận lại.'],
    notice: [(n) => `Bên nào muốn chấm dứt hợp đồng trước thời hạn phải gửi văn bản cho bên kia chậm nhất ${n} ngày trước ngày chấm dứt.`],
  },
}
const NOTICE_DISTRACTOR = 'Bên B thông báo lịch bảo trì định kỳ cho Bên A trước 3 ngày.'

const PENALTY: Record<Pool, Variant<number>[]> = {
  tune: [
    (p) => `Bên vi phạm nghĩa vụ hợp đồng chịu phạt ${p}% giá trị phần nghĩa vụ bị vi phạm.`,
    (p) => `Mức phạt vi phạm là ${words(p)} phần trăm (${p}%) giá trị hợp đồng.`,
  ],
  hold: [
    (p) => `Trường hợp Bên B giao chậm, Bên B chịu phạt 1% giá trị hàng giao chậm cho mỗi tuần chậm, tổng mức phạt không quá ${p}% giá trị hợp đồng.`,
    (p) => `Penalty for breach: ${p}% of the value of the breached obligation.`,
  ],
}

const LIABILITY: Record<Pool, { cap: Variant<number>[]; none: string }> = {
  tune: {
    cap: [
      (c) => (c === 100 ? 'Trách nhiệm bồi thường tối đa của mỗi bên bằng tổng giá trị hợp đồng.' : `Tổng trách nhiệm bồi thường của mỗi bên không vượt quá ${c}% giá trị hợp đồng.`),
    ],
    none: 'Bên vi phạm bồi thường toàn bộ thiệt hại thực tế phát sinh cho bên bị vi phạm.',
  },
  hold: {
    cap: [(c) => `Mức bồi thường thiệt hại tối đa được giới hạn ở ${words(c)} phần trăm giá trị hợp đồng.`],
    none: 'Bên gây thiệt hại phải bồi thường đầy đủ mọi tổn thất trực tiếp và gián tiếp.',
  },
}

const DISPUTE: Record<Pool, Record<Fields['dispute'], Variant<string> | null>> = {
  tune: {
    court_vn: (city) => `Tranh chấp không tự thương lượng được sẽ đưa ra Toà án nhân dân có thẩm quyền tại ${city} giải quyết.`,
    arbitration_vn: () => 'Mọi tranh chấp được giải quyết bằng trọng tài tại Trung tâm Trọng tài Quốc tế Việt Nam (VIAC) theo quy tắc tố tụng của trung tâm này.',
    arbitration_abroad: () => 'Tranh chấp được giải quyết tại Trung tâm Trọng tài Quốc tế Singapore (SIAC), ngôn ngữ trọng tài là tiếng Anh.',
    court_abroad: null,
    none: null,
  },
  hold: {
    court_vn: () => 'Nếu thương lượng không thành, vụ việc được giải quyết tại toà án nơi Bên A đặt trụ sở.',
    arbitration_vn: () => 'Tranh chấp được giải quyết bằng trọng tài thương mại tại Hà Nội.',
    arbitration_abroad: () => 'Any dispute shall be finally settled by arbitration in Hong Kong.',
    court_abroad: null,
    none: null,
  },
}

const CONFIDENTIAL: Record<Pool, string> = {
  tune: 'Các bên giữ bí mật mọi thông tin kinh doanh, kỹ thuật nhận được từ bên kia và không tiết lộ cho bên thứ ba khi chưa có sự đồng ý bằng văn bản.',
  hold: 'Bên B không được tiết lộ cho bất kỳ ai dữ liệu nhận được từ Bên A, trong thời hạn hợp đồng và 02 năm sau đó.',
}

const WARRANTY: Record<Pool, Variant<number>[]> = {
  tune: [(w) => `Bên B bảo hành ${w} tháng kể từ ngày nghiệm thu.`, (w) => `Thời gian bảo hành: ${words(w)} (${w}) tháng.`],
  hold: [
    (w) => (w % 12 === 0 ? `Sản phẩm được bảo hành trong ${words(w / 12)} năm.` : `Bảo hành ${w} tháng hoặc 2.000 giờ vận hành, tuỳ điều kiện nào đến trước.`),
  ],
}

const TYPES = [
  { type: 'CUNG CẤP DỊCH VỤ VỆ SINH VĂN PHÒNG', scope: 'Bên B cung cấp dịch vụ vệ sinh văn phòng hằng ngày tại trụ sở Bên A.', goods: false },
  { type: 'CUNG CẤP PHẦN MỀM QUẢN LÝ BÁN HÀNG', scope: 'Bên B cung cấp, cài đặt và hỗ trợ phần mềm quản lý bán hàng cho 20 cửa hàng của Bên A.', goods: true },
  { type: 'MUA BÁN THIẾT BỊ VĂN PHÒNG', scope: 'Bên B bán và giao cho Bên A máy tính, máy in và máy chiếu theo Phụ lục 1.', goods: true },
  { type: 'BẢO TRÌ HỆ THỐNG ĐIỀU HOÀ', scope: 'Bên B bảo trì định kỳ và sửa chữa hệ thống điều hoà của toà nhà Bên A.', goods: false },
  { type: 'VẬN CHUYỂN HÀNG HOÁ', scope: 'Bên B vận chuyển hàng hoá của Bên A từ kho Hà Nội tới các tỉnh phía Bắc.', goods: false },
  { type: 'CUNG CẤP MÁY LỌC NƯỚC', scope: 'Bên B cung cấp và lắp đặt 30 máy lọc nước cho các văn phòng của Bên A.', goods: true },
]
const LETTERS = 'KLMNPQRSTUVX'
const CITIES = ['Hà Nội', 'TP. Hồ Chí Minh', 'Đà Nẵng']

function build(i: number, pool: Pool, random: () => number): { text: string; truth: Fields } {
  const pick = <T>(xs: readonly T[]): T => xs[Math.floor(random() * xs.length)]
  const t = TYPES[i % TYPES.length]
  const v = pool === 'hold' ? pick([3, 6, 12, 25, 48]) * 1e8 : pick([85, 120, 240, 480, 750, 1250]) * 1e6
  const vat = pick([true, false, null] as const)
  const paymentDays = random() < 0.15 ? null : pick([10, 15, 30, 45, 60])
  const deposit = pick([0, 0, 10, 20, 30, 40, 50])
  const duration = t.goods && random() < 0.4 ? null : pick([6, 12, 24, 36])
  const auto = duration !== null && random() < 0.5
  const notice = auto ? pick([15, 30, 60, 90]) : random() < 0.5 ? pick([15, 30, 45]) : null
  const penalty = random() < 0.15 ? null : pick([5, 8, 10, 12, 15])
  const cap = pick([null, 50, 100, 100])
  const dispute = pick(['court_vn', 'court_vn', 'arbitration_vn', 'arbitration_abroad'] as const)
  const confidentiality = random() < 0.6
  const warranty = t.goods ? pick([6, 12, 18, 24]) : null
  const city = pick(CITIES)
  const supplier = `CÔNG TY CỔ PHẦN MẪU ${LETTERS[i % LETTERS.length]}${pool === 'hold' ? '2' : ''} (DỮ LIỆU MẪU)`

  const clauses: [string, string[]][] = [
    ['Nội dung', [t.scope]],
    ['Giá trị hợp đồng', [pick(VALUE[pool])({ v, vat })]],
    [
      'Thanh toán',
      [
        paymentDays === null ? NO_PAYMENT_DAYS : pick(PAYMENT[pool])(paymentDays),
        ...(deposit ? [pick(DEPOSIT[pool])({ p: deposit, v })] : pool === 'tune' ? ['Hợp đồng này không có khoản tạm ứng.'] : []),
        INVOICE_DISTRACTOR,
      ],
    ],
    [
      'Thời hạn',
      [
        duration === null ? NO_DURATION : pick(DURATION[pool])(duration),
        ...(duration === null ? [] : [auto ? pick(RENEWAL[pool].yes)(notice!) : pick(RENEWAL[pool].no)]),
        ...(!auto && notice !== null ? [pick(RENEWAL[pool].notice)(notice)] : []),
        ...(t.goods ? [] : [NOTICE_DISTRACTOR]),
      ],
    ],
    ...(warranty === null ? [] : ([['Bảo hành', [pick(WARRANTY[pool])(warranty)]]] as [string, string[]][])),
    [
      'Phạt vi phạm và bồi thường',
      [...(penalty === null ? [] : [pick(PENALTY[pool])(penalty)]), cap === null ? LIABILITY[pool].none : pick(LIABILITY[pool].cap)(cap)],
    ],
    ...(confidentiality ? ([['Bảo mật', [CONFIDENTIAL[pool]]]] as [string, string[]][]) : []),
    ['Giải quyết tranh chấp', [DISPUTE[pool][dispute]!(city)]],
    ['Điều khoản chung', ['Hợp đồng được lập thành 02 bản có giá trị như nhau, mỗi bên giữ 01 bản.']],
  ]
  const day = 1 + Math.floor(random() * 27)
  const text = [
    `# HỢP ĐỒNG ${t.type}`,
    '',
    `Số: ${String(i + 1).padStart(2, '0')}/2026/HĐ-MAU (DỮ LIỆU MẪU)`,
    '',
    `Hôm nay, ngày ${day} tháng 12 năm 2026, tại ${city}, chúng tôi gồm:`,
    '',
    '**BÊN A (Bên mua):** CÔNG TY TNHH MẪU H (DỮ LIỆU MẪU). Địa chỉ: Số 1 Đường Mẫu, Hà Nội.',
    '',
    `**BÊN B (Bên cung cấp):** ${supplier}. Địa chỉ: Số ${10 + i} Phố Mẫu, ${city}.`,
    '',
    'Hai bên thống nhất ký hợp đồng với các điều khoản sau:',
    '',
    ...clauses.flatMap(([title, body], n) => [`**Điều ${n + 1}. ${title}**`, '', body.join(' '), '']),
  ].join('\n')
  return {
    text,
    truth: {
      supplier,
      contract_value: v,
      vat_included: vat,
      payment_days: paymentDays,
      deposit_percent: deposit,
      duration_months: duration,
      auto_renewal: auto,
      notice_days: notice,
      penalty_percent: penalty,
      liability_cap_percent: cap,
      dispute,
      confidentiality,
      warranty_months: warranty,
    },
  }
}

if (import.meta.main) {
  for (const [pool, count, seed] of [
    ['tune', 12, 2026],
    ['hold', 8, 9183],
  ] as const) {
    const random = rng(seed)
    const dir = join(root, 'contracts', pool === 'tune' ? 'tuning' : 'holdout')
    mkdirSync(dir, { recursive: true })
    const set = []
    for (let i = 0; i < count; i++) {
      const { text, truth } = build(i, pool, random)
      const file = `${pool === 'tune' ? 'tuning' : 'holdout'}/${String(i + 1).padStart(2, '0')}.md`
      writeFileSync(join(root, 'contracts', file), text)
      set.push({ file, truth })
    }
    writeFileSync(join(root, 'eval', `${pool === 'tune' ? 'contracts' : 'holdout'}.json`), JSON.stringify(set, null, 2) + '\n')
    console.log(`${pool}: ${count} contracts`)
  }
}
