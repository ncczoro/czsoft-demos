/** The contract terms the reviewer extracts, and the JSON schema the model must fill. */

export interface Fields {
  supplier: string | null
  contract_value: number | null
  vat_included: boolean | null
  payment_days: number | null
  deposit_percent: number
  duration_months: number | null
  auto_renewal: boolean
  notice_days: number | null
  penalty_percent: number | null
  liability_cap_percent: number | null
  dispute: 'court_vn' | 'arbitration_vn' | 'court_abroad' | 'arbitration_abroad' | 'none'
  confidentiality: boolean
  warranty_months: number | null
}

export type FieldName = keyof Fields

export const FIELD_NAMES: FieldName[] = [
  'supplier',
  'contract_value',
  'vat_included',
  'payment_days',
  'deposit_percent',
  'duration_months',
  'auto_renewal',
  'notice_days',
  'penalty_percent',
  'liability_cap_percent',
  'dispute',
  'confidentiality',
  'warranty_months',
]

/** What each field means, for the model. */
export const DESCRIPTIONS: Record<FieldName, string> = {
  supplier: 'Full company name of Bên B, the supplier.',
  contract_value: 'Total contract value in VND as a whole number (1,25 tỷ = 1250000000; 85 triệu = 85000000).',
  vat_included: 'true if the value includes VAT (đã gồm VAT/thuế GTGT), false if it excludes it (chưa gồm), null if not stated.',
  payment_days: 'Days Bên A has to pay after the invoice or acceptance. null if no number of days is given. Not the days to issue an invoice.',
  deposit_percent: 'Advance payment or deposit (tạm ứng, đặt cọc) as a percent of the value. 0 if none.',
  duration_months: 'Length of the contract in months (1 năm = 12). null if the contract only has a delivery deadline and no duration.',
  auto_renewal: 'true only if the contract renews or extends automatically unless someone gives notice.',
  notice_days: 'Days of written notice needed to end the contract or stop the renewal. null if none. Not notices about maintenance schedules.',
  penalty_percent: 'Contractual penalty for breach as a percent. If there is a weekly or daily rate with a total maximum, give the maximum. null if no penalty.',
  liability_cap_percent:
    'Maximum total compensation as a percent of the contract value. A cap equal to the total contract value (bằng tổng giá trị hợp đồng) is 100. null only if compensation has no limit.',
  dispute:
    'Where disputes go: court_vn (a Vietnamese court), arbitration_vn (arbitration in Vietnam, such as VIAC or in Hà Nội), court_abroad, arbitration_abroad (such as Singapore or Hong Kong), none if not stated.',
  confidentiality: 'true if there is a confidentiality clause.',
  warranty_months: 'Warranty length in months (1 năm = 12). null if there is no warranty.',
}

const VALUE_TYPES: Record<FieldName, unknown> = {
  supplier: { type: ['string', 'null'] },
  contract_value: { type: ['integer', 'null'] },
  vat_included: { type: ['boolean', 'null'] },
  payment_days: { type: ['integer', 'null'] },
  deposit_percent: { type: 'integer' },
  duration_months: { type: ['integer', 'null'] },
  auto_renewal: { type: 'boolean' },
  notice_days: { type: ['integer', 'null'] },
  penalty_percent: { type: ['integer', 'null'] },
  liability_cap_percent: { type: ['integer', 'null'] },
  dispute: { type: 'string', enum: ['court_vn', 'arbitration_vn', 'court_abroad', 'arbitration_abroad', 'none'] },
  confidentiality: { type: 'boolean' },
  warranty_months: { type: ['integer', 'null'] },
}

/**
 * Each field is { quote, value }, quote first: the model copies the sentence before deciding the value.
 * Whole numbers only, because small models sometimes write broken decimals under a schema.
 */
export const SCHEMA = {
  type: 'object',
  properties: Object.fromEntries(
    FIELD_NAMES.map((name) => [
      name,
      { type: 'object', properties: { quote: { type: 'string' }, value: VALUE_TYPES[name] }, required: ['quote', 'value'] },
    ]),
  ),
  required: FIELD_NAMES,
}

/**
 * Words a quote must contain for its value to count: a payment term has to be quoted from a sentence about payment,
 * not from the sentence about issuing invoices. Compared without accents.
 */
export const TOPICS: Partial<Record<FieldName, RegExp>> = {
  vat_included: /vat|gtgt|gia tri gia tang/,
  payment_days: /thanh toan|payment|pay/,
  deposit_percent: /tam ung|dat coc|advance|deposit/,
  auto_renewal: /gia han|keo dai|renew|extend/,
  notice_days: /cham dut|gia han|keo dai|terminat|renew/,
  penalty_percent: /phat|penalt/,
  liability_cap_percent: /boi thuong|liab|compensat/,
  warranty_months: /bao hanh|warrant/,
}
