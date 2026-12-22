import type { Lang } from './checklists.ts'
import type { Problem } from './inspection.ts'

export const STRINGS = {
  vi: {
    today: 'Lịch hôm nay',
    jobs: (n: number) => `${n} điểm cần kiểm tra`,
    online: 'Có mạng',
    offline: 'Mất mạng',
    waiting: (n: number) => (n ? `${n} phiếu chờ gửi` : 'Đã gửi hết'),
    status: { todo: 'Chưa làm', doing: (a: number, t: number) => `Đang làm ${a}/${t}`, queued: 'Chờ gửi', sent: (t: string) => `Đã gửi ${t}` },
    back: 'Lịch hôm nay',
    pass: 'Đạt',
    fail: 'Không đạt',
    na: 'K/A',
    naLong: 'Không áp dụng',
    reading: 'Số đo',
    note: 'Ghi chú lỗi (bắt buộc khi không đạt)',
    notePlaceholder: 'Thấy gì, ở đâu, đã báo ai',
    summary: (p: number, f: number, n: number) => `${p} đạt · ${f} không đạt · ${n} K/A`,
    finish: 'Hoàn thành và gửi',
    problem: (p: Problem, label: string) =>
      p.why === 'unanswered' ? `Chưa trả lời: ${label}` : p.why === 'note-needed' ? `Cần ghi chú: ${label}` : `Không phải số: ${label}`,
    savedHere: 'Mọi câu trả lời được lưu ngay trên máy, kể cả khi mất mạng.',
    finished: (t: string) => `Hoàn thành lúc ${t}.`,
    outbox: 'Hộp thư đi',
    outboxEmpty: 'Không còn phiếu nào chờ gửi.',
    attempt: (n: number) => (n ? `Đã thử ${n} lần` : 'Chưa gửi'),
    nextTry: (s: number) => `thử lại sau ${s} giây`,
    reasons: { offline: 'không có mạng', 'reply lost': 'mất phản hồi' } as Record<string, string>,
    sendNow: 'Gửi ngay',
    sentList: 'Đã gửi',
    office: (n: number) => `Văn phòng đã lưu ${n} phiếu`,
    flaky: 'Mô phỏng mạng chập chờn: mất 1 nửa phản hồi',
    flakyHint: 'Phiếu vẫn chỉ được lưu một lần: mỗi phiếu có mã riêng, gửi lại không tạo bản trùng.',
    reset: 'Đặt lại dữ liệu mẫu',
    sample: 'Dữ liệu mẫu: công ty, địa điểm và nhân viên đều là giả định.',
    language: 'EN',
    languageName: 'English',
  },
  en: {
    today: "Today's visits",
    jobs: (n: number) => `${n} sites to inspect`,
    online: 'Online',
    offline: 'Offline',
    waiting: (n: number) => (n ? `${n} waiting to send` : 'All sent'),
    status: { todo: 'To do', doing: (a: number, t: number) => `In progress ${a}/${t}`, queued: 'Waiting to send', sent: (t: string) => `Sent ${t}` },
    back: "Today's visits",
    pass: 'Pass',
    fail: 'Fail',
    na: 'N/A',
    naLong: 'Not applicable',
    reading: 'Reading',
    note: 'What was wrong (required for a fail)',
    notePlaceholder: 'What, where, who was told',
    summary: (p: number, f: number, n: number) => `${p} pass · ${f} fail · ${n} N/A`,
    finish: 'Finish and send',
    problem: (p: Problem, label: string) =>
      p.why === 'unanswered' ? `Not answered: ${label}` : p.why === 'note-needed' ? `Needs a note: ${label}` : `Not a number: ${label}`,
    savedHere: 'Every answer is saved on the phone at once, with or without a network.',
    finished: (t: string) => `Finished at ${t}.`,
    outbox: 'Outbox',
    outboxEmpty: 'Nothing is waiting to be sent.',
    attempt: (n: number) => (n ? `Tried ${n} ${n === 1 ? 'time' : 'times'}` : 'Not sent yet'),
    nextTry: (s: number) => `next try in ${s} s`,
    reasons: { offline: 'no network', 'reply lost': 'reply lost' } as Record<string, string>,
    sendNow: 'Send now',
    sentList: 'Sent',
    office: (n: number) => `Head office has stored ${n} ${n === 1 ? 'checklist' : 'checklists'}`,
    flaky: 'Simulate a weak network: lose half the replies',
    flakyHint: 'Each checklist is still stored once: every one has its own id, so a retry cannot create a copy.',
    reset: 'Reset the sample data',
    sample: 'Sample data: the company, sites and staff are invented.',
    language: 'VI',
    languageName: 'Tiếng Việt',
  },
} satisfies Record<Lang, unknown>

export type Strings = (typeof STRINGS)['vi']

export const clock = (iso: string) => {
  const d = new Date(iso)
  return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`
}
