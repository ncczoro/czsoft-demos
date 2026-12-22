/**
 * The contract checklist of the invented buyer, CÔNG TY TNHH MẪU H. These are that company's internal rules for
 * what its legal or finance team must look at, not legal advice. Code applies them, so the same terms always give the
 * same flags.
 */
import type { Fields } from './fields.ts'

export type Severity = 'high' | 'medium' | 'low' | 'info'

export interface Flag {
  id: string
  severity: Severity
  field: keyof Fields
  vi: string
  en: string
}

export const POLICY = {
  maxPenaltyPercent: 8,
  minPaymentDays: 30,
  maxDepositPercent: 30,
  minRenewalNoticeDays: 30,
  minWarrantyMonths: 12,
  directorApprovalFrom: 500_000_000,
}

export function checklist(f: Fields): Flag[] {
  const flags: Flag[] = []
  const add = (id: string, severity: Severity, field: keyof Fields, vi: string, en: string) => flags.push({ id, severity, field, vi, en })
  if (f.penalty_percent !== null && f.penalty_percent > POLICY.maxPenaltyPercent) {
    add(
      'penalty',
      'high',
      'penalty_percent',
      `Phạt vi phạm ${f.penalty_percent}%, cao hơn mức ${POLICY.maxPenaltyPercent}% trong quy định nội bộ. Chuyển pháp chế xem.`,
      `Penalty of ${f.penalty_percent}%, above the ${POLICY.maxPenaltyPercent}% in the internal rules. Send to legal.`,
    )
  }
  if (f.dispute === 'arbitration_abroad' || f.dispute === 'court_abroad') {
    add('dispute', 'high', 'dispute', 'Tranh chấp giải quyết ở nước ngoài: chi phí và thời gian cao.', 'Disputes are resolved abroad: high cost and time.')
  }
  if (f.payment_days === null || f.payment_days < POLICY.minPaymentDays) {
    add(
      'payment',
      'medium',
      'payment_days',
      f.payment_days === null ? 'Không ghi số ngày thanh toán.' : `Thanh toán trong ${f.payment_days} ngày, ngắn hơn ${POLICY.minPaymentDays} ngày.`,
      f.payment_days === null ? 'No payment period in days.' : `Payment within ${f.payment_days} days, shorter than ${POLICY.minPaymentDays}.`,
    )
  }
  if (f.deposit_percent > POLICY.maxDepositPercent) {
    add(
      'deposit',
      'medium',
      'deposit_percent',
      `Tạm ứng ${f.deposit_percent}%, cao hơn ${POLICY.maxDepositPercent}%.`,
      `Advance payment of ${f.deposit_percent}%, above ${POLICY.maxDepositPercent}%.`,
    )
  }
  if (f.auto_renewal && (f.notice_days === null || f.notice_days < POLICY.minRenewalNoticeDays)) {
    add(
      'renewal',
      'medium',
      'auto_renewal',
      `Tự động gia hạn, chỉ báo trước ${f.notice_days ?? '?'} ngày để dừng: cần ghi lịch nhắc.`,
      `Renews automatically with only ${f.notice_days ?? '?'} days' notice to stop it: set a reminder.`,
    )
  }
  if (f.liability_cap_percent === null) {
    add('liability', 'medium', 'liability_cap_percent', 'Không giới hạn trách nhiệm bồi thường.', 'Compensation is not capped.')
  }
  if (f.warranty_months !== null && f.warranty_months < POLICY.minWarrantyMonths) {
    add(
      'warranty',
      'low',
      'warranty_months',
      `Bảo hành ${f.warranty_months} tháng, ngắn hơn ${POLICY.minWarrantyMonths} tháng.`,
      `Warranty of ${f.warranty_months} months, shorter than ${POLICY.minWarrantyMonths}.`,
    )
  }
  if (!f.confidentiality) {
    add('confidentiality', 'low', 'confidentiality', 'Không có điều khoản bảo mật.', 'No confidentiality clause.')
  }
  if (f.contract_value !== null && f.contract_value >= POLICY.directorApprovalFrom) {
    add('approval', 'info', 'contract_value', 'Giá trị từ 500 triệu đồng: cần Giám đốc duyệt.', 'Value of 500 million VND or more: needs the director’s approval.')
  }
  return flags
}
