/**
 * Checklist templates and today's inspections for CÔNG TY TNHH MẪU J, an invented facilities company that checks
 * fire safety and food hygiene in shops. All sites and people are synthetic.
 */

export type Lang = 'vi' | 'en'
export type Text = Record<Lang, string>

export type Item =
  | { id: string; kind: 'check'; label: Text; hint?: Text }
  /** A reading, passed when it falls between min and max. */
  | { id: string; kind: 'number'; label: Text; unit: string; min: number; max: number; hint?: Text }

export interface Template {
  id: string
  title: Text
  items: Item[]
}

export interface Job {
  id: string
  templateId: string
  site: string
  address: string
  /** HH:MM, the planned visit time. */
  time: string
}

export const COMPANY = 'CÔNG TY TNHH MẪU J (DỮ LIỆU MẪU)'

export const TEMPLATES: Template[] = [
  {
    id: 'fire',
    title: { vi: 'PCCC hằng tháng', en: 'Monthly fire safety' },
    items: [
      { id: 'extinguisher', kind: 'check', label: { vi: 'Bình chữa cháy đủ áp, kim ở vạch xanh', en: 'Extinguishers charged, needle in the green' } },
      { id: 'exits', kind: 'check', label: { vi: 'Lối thoát hiểm thông thoáng, không khoá', en: 'Exits clear and unlocked' } },
      { id: 'signs', kind: 'check', label: { vi: 'Đèn EXIT và đèn sự cố sáng', en: 'Exit signs and emergency lights work' } },
      { id: 'panel', kind: 'check', label: { vi: 'Tủ điện đóng, không để vật dễ cháy', en: 'Electrical panel closed, nothing flammable near it' } },
      { id: 'log', kind: 'check', label: { vi: 'Sổ kiểm tra PCCC ký đủ tháng trước', en: "Last month's fire log signed" } },
    ],
  },
  {
    id: 'food',
    title: { vi: 'Vệ sinh an toàn thực phẩm', en: 'Food hygiene' },
    items: [
      { id: 'fridge', kind: 'number', label: { vi: 'Nhiệt độ tủ mát', en: 'Fridge temperature' }, unit: '°C', min: 0, max: 5, hint: { vi: 'Đạt khi từ 0 đến 5 °C', en: 'Passes from 0 to 5 °C' } },
      { id: 'freezer', kind: 'number', label: { vi: 'Nhiệt độ tủ đông', en: 'Freezer temperature' }, unit: '°C', min: -30, max: -18, hint: { vi: 'Đạt khi từ −30 đến −18 °C', en: 'Passes from −30 to −18 °C' } },
      { id: 'dates', kind: 'check', label: { vi: 'Nguyên liệu còn hạn, có nhãn ngày mở', en: 'Ingredients in date and labelled when opened' } },
      { id: 'staff', kind: 'check', label: { vi: 'Nhân viên đội mũ, đeo găng, đeo khẩu trang', en: 'Staff wear caps, gloves and masks' } },
      { id: 'sink', kind: 'check', label: { vi: 'Bồn rửa tay có xà phòng và khăn giấy', en: 'Hand sink has soap and paper towels' } },
    ],
  },
]

export const JOBS: Job[] = [
  { id: 'J-1041', templateId: 'fire', site: 'Cửa hàng MẪU Q1-03', address: '12 Đường Mẫu 3, P. Mẫu Một', time: '08:30' },
  { id: 'J-1042', templateId: 'food', site: 'Bếp trung tâm MẪU', address: '45 Đường Mẫu 7, P. Mẫu Hai', time: '10:00' },
  { id: 'J-1043', templateId: 'fire', site: 'Cửa hàng MẪU Q3-11', address: '8 Đường Mẫu 11, P. Mẫu Ba', time: '13:30' },
  { id: 'J-1044', templateId: 'food', site: 'Quầy MẪU sân bay', address: '1 Đường Mẫu 2, P. Mẫu Bốn', time: '15:00' },
]

export const templateFor = (job: Job): Template => TEMPLATES.find((t) => t.id === job.templateId)!
