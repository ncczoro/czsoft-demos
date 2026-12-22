// Receipt reader page. Plain JavaScript, no build step.
const STRINGS = {
  vi: {
    title: 'Đọc phiếu thanh toán',
    lede: 'Chụp hoặc chọn ảnh một phiếu thanh toán. Mô hình chạy trên máy đọc tên cửa hàng, ngày, từng dòng hàng và tổng tiền; mã cộng lại các con số, phiếu nào không khớp thì chuyển cho người kiểm tra.',
    notice: 'Dữ liệu mẫu: các phiếu, cửa hàng và số tiền đều là giả định.',
    samples: 'Ảnh mẫu',
    upload: 'Hoặc tải ảnh của bạn lên (JPEG, PNG)',
    photo: 'Ảnh đang chọn',
    read: 'Đọc phiếu',
    empty: 'Kết quả hiện ở đây: cửa hàng, ngày, từng dòng hàng, tổng tiền và các bước kiểm tra.',
    reading: 'Đang đọc ảnh… thường mất 15 đến 30 giây trên máy tính xách tay.',
    pass: 'Các con số khớp nhau',
    flagged: (n) => `Cần người kiểm tra: ${n} điểm không khớp`,
    details: 'Thông tin phiếu',
    merchant: 'Cửa hàng',
    number: 'Số phiếu',
    date: 'Ngày',
    time: 'Giờ',
    payment: 'Thanh toán',
    payments: { cash: 'Tiền mặt', card: 'Thẻ', transfer: 'Chuyển khoản', ewallet: 'Ví điện tử', unknown: 'Không rõ' },
    items: 'Các dòng hàng',
    name: 'Tên hàng',
    qty: 'SL',
    unitPrice: 'Đơn giá',
    amount: 'Thành tiền',
    subtotal: 'Tổng tiền hàng',
    discount: 'Giảm giá',
    vatAdded: 'VAT (cộng thêm)',
    vatIncluded: 'VAT (đã gồm trong giá)',
    total: 'Tổng thanh toán',
    checks: 'Kiểm tra bằng mã',
    ok: 'Đạt',
    bad: 'Sai',
    check: {
      items: [(c, r) => `Đọc được ${r.items.length} dòng hàng`, () => 'Không đọc được dòng hàng nào'],
      line: [() => 'Mỗi dòng: SL × đơn giá = thành tiền', (c) => `Dòng ${c.line}: SL × đơn giá = ${money(c.expected)}, phiếu ghi ${money(c.found)}`],
      sum: [() => 'Cộng các dòng bằng tổng tiền hàng', (c) => `Cộng các dòng được ${money(c.expected)}, phiếu ghi tổng tiền hàng ${money(c.found)}`],
      total: [() => 'Tiền hàng − giảm giá (+ VAT nếu cộng thêm) = tổng thanh toán', (c) => `Tiền hàng − giảm giá (+ VAT) = ${money(c.expected)}, phiếu ghi ${money(c.found)}`],
      vat: [() => 'VAT đúng mức 5%, 8% hoặc 10%', (c) => `VAT ${money(c.found)} không khớp mức 5%, 8% hay 10% (gần nhất ${money(c.expected)})`],
      date: [() => 'Ngày hợp lệ, không ở tương lai', (c) => (c.found ? `Ngày ${c.found} ở sau hôm nay` : 'Không đọc được ngày')],
    },
    seconds: (s) => `Đọc trong ${s} giây.`,
    csv: 'Tải CSV',
    none: 'Không ghi',
    error: 'Có lỗi',
    tooBig: 'Ảnh không đọc được. Hãy chọn ảnh JPEG hoặc PNG.',
    footer: (model) => `Bản mẫu của CZsoft. Mô hình ${model} chạy trên máy này qua Ollama: ảnh không gửi ra ngoài. Kết quả do AI đọc; phiếu nào không khớp cần người xem lại.`,
    language: 'English',
  },
  en: {
    title: 'Receipt reader',
    lede: 'Take or pick a photo of a receipt. A model running on this computer reads the shop, the date, each line and the totals; code adds the numbers up again and sends any receipt that does not add up to a person.',
    notice: 'Sample data: the receipts, shops and amounts are invented.',
    samples: 'Sample photos',
    upload: 'Or upload your own photo (JPEG, PNG)',
    photo: 'Selected photo',
    read: 'Read the receipt',
    empty: 'The reading appears here: shop, date, each line, the totals and the checks.',
    reading: 'Reading the photo… this usually takes 15 to 30 seconds on a laptop.',
    pass: 'The numbers add up',
    flagged: (n) => `Needs a person: ${n} ${n === 1 ? 'thing does' : 'things do'} not add up`,
    details: 'Receipt details',
    merchant: 'Shop',
    number: 'Receipt no.',
    date: 'Date',
    time: 'Time',
    payment: 'Paid by',
    payments: { cash: 'Cash', card: 'Card', transfer: 'Bank transfer', ewallet: 'E-wallet', unknown: 'Unknown' },
    items: 'Lines',
    name: 'Item',
    qty: 'Qty',
    unitPrice: 'Unit price',
    amount: 'Amount',
    subtotal: 'Subtotal',
    discount: 'Discount',
    vatAdded: 'VAT (added)',
    vatIncluded: 'VAT (included in prices)',
    total: 'Total paid',
    checks: 'Checks done by code',
    ok: 'Pass',
    bad: 'Fail',
    check: {
      items: [(c, r) => `${r.items.length} lines read`, () => 'No lines could be read'],
      line: [() => 'Each line: quantity × unit price = amount', (c) => `Line ${c.line}: quantity × unit price = ${money(c.expected)}, the receipt says ${money(c.found)}`],
      sum: [() => 'The lines add up to the subtotal', (c) => `The lines add up to ${money(c.expected)}, the receipt says ${money(c.found)}`],
      total: [() => 'Subtotal − discount (+ VAT when added) = total', (c) => `Subtotal − discount (+ VAT) = ${money(c.expected)}, the receipt says ${money(c.found)}`],
      vat: [() => 'VAT matches a 5%, 8% or 10% rate', (c) => `VAT ${money(c.found)} matches no 5%, 8% or 10% rate (nearest ${money(c.expected)})`],
      date: [() => 'A real date, not in the future', (c) => (c.found ? `The date ${c.found} is after today` : 'No date could be read')],
    },
    seconds: (s) => `Read in ${s} seconds.`,
    csv: 'Download CSV',
    none: 'Not printed',
    error: 'Something went wrong',
    tooBig: 'That photo could not be opened. Choose a JPEG or PNG photo.',
    footer: (model) => `A CZsoft demo. The ${model} model runs on this computer through Ollama: photos are not sent anywhere. Readings are made by AI; any receipt that does not add up needs a person to look.`,
    language: 'Tiếng Việt',
  },
}

const params = new URLSearchParams(location.search)
let lang = params.get('lang') === 'en' ? 'en' : 'vi'
let data = { model: '', samples: [] }
let selected = params.get('sample') ?? 'T01'
let uploaded = null // { url, image } for a photo the visitor chose
let result = null
let busy = false
let error = ''
const app = document.querySelector('#app')

const esc = (value) =>
  String(value ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
const money = (n) => `${new Intl.NumberFormat(lang === 'vi' ? 'vi-VN' : 'en-US').format(n ?? 0)} ₫`
const photoUrl = () => uploaded?.url ?? data.samples.find((s) => s.id === selected)?.image ?? ''

function checksHtml() {
  const t = STRINGS[lang]
  return result.checks
    .map((c) => {
      const [pass, fail] = t.check[c.code]
      return `<li><span class="pill ${c.ok ? 'ok' : 'bad'}">${c.ok ? t.ok : t.bad}</span> ${esc(c.ok ? pass(c, result.receipt) : fail(c, result.receipt))}</li>`
    })
    .join('')
}

function resultHtml() {
  const t = STRINGS[lang]
  if (error) return `<p class="bad" role="alert">${t.error}: ${esc(error)}</p>`
  if (busy) return `<p class="panel muted" role="status">${t.reading}</p>`
  if (!result) return `<p class="panel muted">${t.empty}</p>`
  const r = result.receipt
  const failed = result.checks.filter((c) => !c.ok)
  const badLines = new Set(failed.filter((c) => c.code === 'line').map((c) => c.line))
  const cell = (v) => (v ? esc(v) : `<span class="muted">${t.none}</span>`)
  return `
    <p class="status ${result.ok ? 'ok' : 'warn'}" role="status" id="status">${result.ok ? t.pass : t.flagged(failed.length)}</p>
    <section class="panel" aria-labelledby="details-h">
      <div class="head"><h2 id="details-h">${t.details}</h2><span class="muted small">${t.seconds(Math.round(result.ms / 1000))}</span></div>
      <dl class="details">
        <div><dt>${t.merchant}</dt><dd>${cell(r.merchant)}</dd></div>
        <div><dt>${t.number}</dt><dd>${cell(r.number)}</dd></div>
        <div><dt>${t.date}</dt><dd>${cell(r.date)}</dd></div>
        <div><dt>${t.time}</dt><dd>${cell(r.time)}</dd></div>
        <div><dt>${t.payment}</dt><dd>${t.payments[r.payment]}</dd></div>
      </dl>
    </section>
    <section class="panel" aria-labelledby="items-h">
      <h2 id="items-h">${t.items}</h2>
      <div class="scroll"><table>
        <thead><tr><th>#</th><th>${t.name}</th><th class="num">${t.qty}</th><th class="num">${t.unitPrice}</th><th class="num">${t.amount}</th></tr></thead>
        <tbody>${r.items
          .map(
            (l, i) =>
              `<tr class="${badLines.has(i + 1) ? 'badrow' : ''}"><td>${i + 1}</td><td>${esc(l.name)}</td><td class="num">${l.qty}</td><td class="num">${money(l.unitPrice)}</td><td class="num">${money(l.amount)}</td></tr>`,
          )
          .join('')}</tbody>
        <tbody class="sums">
          <tr><th colspan="4">${t.subtotal}</th><td class="num">${money(r.subtotal)}</td></tr>
          ${r.discount ? `<tr><th colspan="4">${t.discount}</th><td class="num">−${money(r.discount)}</td></tr>` : ''}
          ${r.vat ? `<tr><th colspan="4">${r.vatAdded ? t.vatAdded : t.vatIncluded}</th><td class="num">${r.vatAdded ? '+' : ''}${money(r.vat)}</td></tr>` : ''}
          <tr class="grand"><th colspan="4">${t.total}</th><td class="num">${money(r.total)}</td></tr>
        </tbody>
      </table></div>
    </section>
    <section class="panel" aria-labelledby="checks-h">
      <h2 id="checks-h">${t.checks}</h2>
      <ul class="checks">${checksHtml()}</ul>
      <div class="actions"><button class="button secondary" id="csv" type="button">${t.csv}</button></div>
    </section>`
}

function render() {
  const t = STRINGS[lang]
  document.documentElement.lang = lang
  app.innerHTML = `
    <header class="top">
      <p class="brand">CÔNG TY TNHH MẪU I (DỮ LIỆU MẪU)</p>
      <button class="link" id="lang" type="button" lang="${lang === 'vi' ? 'en' : 'vi'}">${t.language}</button>
    </header>
    <h1>${t.title}</h1>
    <p class="lede">${t.lede}</p>
    <p class="notice">${t.notice}</p>
    <div class="panel picker">
      <h2>${t.samples}</h2>
      <div class="thumbs">${data.samples
        .map(
          (s) =>
            `<button class="thumb" type="button" data-sample="${esc(s.id)}" aria-pressed="${!uploaded && s.id === selected}" ${busy ? 'disabled' : ''}><img src="${esc(s.image)}" alt="${esc(s.merchant)}" loading="lazy" width="56" height="72" /></button>`,
        )
        .join('')}</div>
      <div class="upload">
        <div><label for="file">${t.upload}</label><input id="file" type="file" accept="image/jpeg,image/png" ${busy ? 'disabled' : ''} /></div>
        <button class="button" id="go" type="button" ${busy ? 'disabled' : ''}>${t.read}</button>
      </div>
    </div>
    <div class="layout">
      <figure class="panel preview"><img src="${esc(photoUrl())}" alt="${t.photo}" /></figure>
      <div id="result">${resultHtml()}</div>
    </div>
    <footer class="foot">${t.footer(esc(data.model))}</footer>`
}

/** A photo as base64 JPEG, at most 1600 pixels on its longest side, so a phone photo stays small and quick to read. */
function shrink(file) {
  return new Promise((resolve, reject) => {
    const url = URL.createObjectURL(file)
    const img = new Image()
    img.onload = () => {
      const scale = Math.min(1, 1600 / Math.max(img.naturalWidth, img.naturalHeight))
      const canvas = document.createElement('canvas')
      canvas.width = Math.round(img.naturalWidth * scale)
      canvas.height = Math.round(img.naturalHeight * scale)
      canvas.getContext('2d').drawImage(img, 0, 0, canvas.width, canvas.height)
      resolve({ url, image: canvas.toDataURL('image/jpeg', 0.88) })
    }
    img.onerror = () => reject(new Error(STRINGS[lang].tooBig))
    img.src = url
  })
}

async function sampleImage() {
  const blob = await (await fetch(photoUrl())).blob()
  return new Promise((resolve) => {
    const reader = new FileReader()
    reader.onload = () => resolve(reader.result)
    reader.readAsDataURL(blob)
  })
}

async function run() {
  busy = true
  error = ''
  result = null
  render()
  try {
    const image = uploaded ? uploaded.image : await sampleImage()
    const response = await fetch('/api/read', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ image }) })
    const body = await response.json()
    if (!response.ok) throw new Error(body.error)
    result = body
  } catch (e) {
    error = e.message
  }
  busy = false
  render()
  if (matchMedia('(max-width: 60rem)').matches) document.querySelector('#status')?.scrollIntoView({ block: 'start' })
}

function downloadCsv() {
  const r = result.receipt
  const head = ['merchant', 'number', 'date', 'time', 'payment', 'line', 'item', 'qty', 'unit_price', 'amount', 'subtotal', 'discount', 'vat', 'vat_added', 'total', 'checks']
  // Text read from a photo could start with = + - @ and run as a formula in a spreadsheet: prefix it with '.
  const quote = (v) => `"${(typeof v === 'string' && /^[=+\-@\t\r]/.test(v) ? `'${v}` : String(v)).replace(/"/g, '""')}"`
  const rows = (r.items.length ? r.items : [{ name: '', qty: '', unitPrice: '', amount: '' }]).map((l, i) =>
    [r.merchant, r.number, r.date, r.time, r.payment, i + 1, l.name, l.qty, l.unitPrice, l.amount, r.subtotal, r.discount, r.vat, r.vatAdded, r.total, result.ok ? 'pass' : 'needs a person']
      .map(quote)
      .join(','),
  )
  const blob = new Blob(['﻿' + [head.join(','), ...rows].join('\r\n')], { type: 'text/csv;charset=utf-8' })
  const a = document.createElement('a')
  a.href = URL.createObjectURL(blob)
  a.download = `receipt-${(r.number || r.date || 'unknown').replace(/[^\w-]+/g, '_')}.csv`
  a.click()
  URL.revokeObjectURL(a.href)
}

app.addEventListener('change', async (event) => {
  if (event.target.id !== 'file' || !event.target.files[0]) return
  try {
    uploaded = await shrink(event.target.files[0])
    error = ''
  } catch (e) {
    error = e.message
  }
  result = null
  render()
})
app.addEventListener('click', (event) => {
  const thumb = event.target.closest('[data-sample]')
  if (thumb) {
    selected = thumb.dataset.sample
    uploaded = null
    result = null
    error = ''
    render()
    document.querySelector(`[data-sample="${selected}"]`)?.focus()
    return
  }
  if (event.target.id === 'go') return run()
  if (event.target.id === 'csv') return downloadCsv()
  if (event.target.id === 'lang') {
    lang = lang === 'vi' ? 'en' : 'vi'
    const url = new URL(location.href)
    url.searchParams.set('lang', lang)
    history.replaceState(null, '', url)
    render()
    document.querySelector('#lang').focus()
  }
})

data = await (await fetch('/api/samples')).json()
if (!data.samples.some((s) => s.id === selected)) selected = data.samples[0]?.id
render()
if (params.get('run') === '1') run()
