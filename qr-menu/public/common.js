// Shared by the guest, kitchen and table pages: language, formatting, the page header.
export const STRINGS = {
  vi: {
    table: (n) => `Bàn ${n}`,
    categories: { main: 'Món chính', side: 'Món phụ', drink: 'Đồ uống' },
    soldOut: 'Hết món',
    add: 'Thêm',
    remove: 'Bớt',
    note: 'Ghi chú cho bếp',
    notePlaceholder: 'Ví dụ: ít hành, không đá',
    send: (n, total) => `Gửi ${n} món · ${total}`,
    nothing: 'Chọn món để gọi.',
    sendEmpty: 'Gửi món',
    sent: 'Đã gửi món tới bếp.',
    yourOrders: 'Món bạn đã gọi',
    noOrders: 'Chưa gọi món nào.',
    status: { new: 'Bếp đã nhận', cooking: 'Đang làm', ready: 'Xong, mời nhận món', served: 'Đã phục vụ' },
    scan: 'Hãy quét mã QR trên bàn để gọi món.',
    scanDemo: 'Bản mẫu: mở trang mã QR các bàn để chọn một bàn.',
    tablesLink: 'Mã QR các bàn',
    kitchenLink: 'Màn hình bếp',
    errors: { 'sold-out': 'Một món vừa hết. Hãy chọn món khác.', table: 'Mã bàn không hợp lệ.', default: 'Không gửi được, hãy thử lại.' },
    kitchen: 'Màn hình bếp',
    columns: { new: 'Mới', cooking: 'Đang làm', ready: 'Xong' },
    next: { new: 'Bắt đầu làm', cooking: 'Xong', ready: 'Đã mang ra' },
    minutes: (n) => (n < 1 ? 'vừa xong' : `${n} phút trước`),
    empty: 'Trống',
    soldOutTitle: 'Đánh dấu hết món',
    live: 'Cập nhật trực tiếp',
    offline: 'Mất kết nối, đang thử lại…',
    tables: 'Mã QR các bàn',
    tablesHelp: 'In và dán lên bàn. Mỗi mã chứa một khoá riêng của bàn đó, nên không thể sửa số bàn trong đường dẫn để gọi món hộ bàn khác.',
    sample: 'Dữ liệu mẫu: quán ăn và thực đơn là giả định.',
  },
  en: {
    table: (n) => `Table ${n}`,
    categories: { main: 'Mains', side: 'Sides', drink: 'Drinks' },
    soldOut: 'Sold out',
    add: 'Add',
    remove: 'Remove',
    note: 'Note for the kitchen',
    notePlaceholder: 'For example: less onion, no ice',
    send: (n, total) => `Send ${n} ${n === 1 ? 'item' : 'items'} · ${total}`,
    nothing: 'Choose dishes to order.',
    sendEmpty: 'Send order',
    sent: 'Sent to the kitchen.',
    yourOrders: 'Your orders',
    noOrders: 'Nothing ordered yet.',
    status: { new: 'Kitchen has it', cooking: 'Cooking', ready: 'Ready to collect', served: 'Served' },
    scan: 'Scan the QR code on your table to order.',
    scanDemo: 'Demo: open the table QR codes page and pick a table.',
    tablesLink: 'Table QR codes',
    kitchenLink: 'Kitchen screen',
    errors: { 'sold-out': 'A dish has just sold out. Please choose another.', table: 'This table code is not valid.', default: 'Could not send. Please try again.' },
    kitchen: 'Kitchen screen',
    columns: { new: 'New', cooking: 'Cooking', ready: 'Ready' },
    next: { new: 'Start cooking', cooking: 'Done', ready: 'Served' },
    minutes: (n) => (n < 1 ? 'just now' : `${n} min ago`),
    empty: 'Empty',
    soldOutTitle: 'Mark as sold out',
    live: 'Live',
    offline: 'Connection lost, retrying…',
    tables: 'Table QR codes',
    tablesHelp: 'Print and stick on each table. Each code carries a key for that table, so changing the table number in the address does not let anyone order for another table.',
    sample: 'Sample data: the restaurant and menu are invented.',
  },
}

export const lang = { value: navigator.language.toLowerCase().startsWith('vi') ? 'vi' : 'en' }
export const t = () => STRINGS[lang.value]
export const esc = (text) => String(text).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`)
export const money = (n) => (lang.value === 'vi' ? `${n.toLocaleString('vi-VN')} ₫` : `${n.toLocaleString('en-US')} VND`)

export function header(title, restaurant) {
  document.documentElement.lang = lang.value
  return `<header class="top">
    <p class="brand">${esc(restaurant ?? 'CZsoft · demo')}</p>
    <button class="link" data-action="lang">${lang.value === 'vi' ? 'English' : 'Tiếng Việt'}</button>
  </header>
  <h1>${esc(title)}</h1>`
}

/** Opens the live event stream; `onEvent` runs for each event, `onState` when the connection drops or returns. */
export function live(url, onEvent, onState) {
  const source = new EventSource(url)
  for (const name of ['order', 'status', 'menu']) source.addEventListener(name, (event) => onEvent(name, JSON.parse(event.data)))
  source.onopen = () => onState(true)
  source.onerror = () => onState(false)
  return source
}
