// Booking page. Plain JavaScript, no build step. Times are shown in Vietnam time whatever the visitor's zone.
const STRINGS = {
  vi: {
    title: 'Đặt lịch khám',
    lede: 'Khách chọn dịch vụ, ngày và giờ còn trống, rồi nhận mã lịch hẹn và tệp lịch để thêm vào điện thoại. Hai người không thể đặt trùng một giờ của cùng một bác sĩ.',
    notice: 'Dữ liệu mẫu: phòng khám, bác sĩ và khách đều là giả định.',
    book: 'Đặt lịch',
    staff: 'Lịch làm việc (nhân viên)',
    service: '1. Chọn dịch vụ',
    date: '2. Chọn ngày',
    time: '3. Chọn giờ',
    details: '4. Thông tin của bạn',
    minutes: (n) => `${n} phút`,
    closed: 'Nghỉ',
    morning: 'Sáng',
    afternoon: 'Chiều',
    noSlots: 'Ngày này đã kín lịch. Hãy chọn ngày khác.',
    pickFirst: 'Chọn dịch vụ và ngày trước.',
    name: 'Họ và tên',
    phone: 'Số điện thoại di động',
    submit: (time) => `Đặt lịch lúc ${time}`,
    booked: 'Đã đặt lịch',
    code: 'Mã lịch hẹn',
    with: 'Bác sĩ',
    addCalendar: 'Thêm vào lịch (.ics)',
    cancel: 'Huỷ lịch hẹn',
    cancelled: 'Đã huỷ lịch hẹn.',
    again: 'Đặt lịch khác',
    errors: {
      taken: 'Vừa có người đặt giờ này. Hãy chọn giờ khác.',
      phone: 'Số di động gồm 10 chữ số, bắt đầu bằng 03, 05, 07, 08 hoặc 09.',
      name: 'Nhập họ tên (2 đến 80 ký tự).',
      start: 'Giờ này không còn đặt được. Hãy chọn giờ khác.',
      server: 'Có lỗi, hãy thử lại.',
    },
    day: 'Ngày',
    serviceLabel: 'Dịch vụ',
    timeLabel: 'Giờ',
    nobody: 'Chưa có lịch hẹn.',
    customer: 'Khách',
    status: 'Trạng thái',
    statusCancelled: 'Đã huỷ',
    statusBooked: 'Đã đặt',
    footer: 'Bản mẫu của CZsoft. Dữ liệu lưu trong tệp SQLite trên máy chạy demo.',
  },
  en: {
    title: 'Book an appointment',
    lede: 'Customers pick a service, a day and a free time, then get a booking code and a calendar file for their phone. Two people cannot book the same doctor at the same time.',
    notice: 'Sample data: the clinic, doctors and customers are invented.',
    book: 'Book',
    staff: 'Schedule (staff)',
    service: '1. Choose a service',
    date: '2. Choose a day',
    time: '3. Choose a time',
    details: '4. Your details',
    minutes: (n) => `${n} min`,
    closed: 'Closed',
    morning: 'Morning',
    afternoon: 'Afternoon',
    noSlots: 'This day is fully booked. Please choose another.',
    pickFirst: 'Choose a service and a day first.',
    name: 'Full name',
    phone: 'Mobile number',
    submit: (time) => `Book for ${time}`,
    booked: 'Booked',
    code: 'Booking code',
    with: 'Doctor',
    addCalendar: 'Add to calendar (.ics)',
    cancel: 'Cancel the booking',
    cancelled: 'The booking is cancelled.',
    again: 'Make another booking',
    errors: {
      taken: 'Someone has just booked this time. Please choose another.',
      phone: 'A mobile number has 10 digits and starts with 03, 05, 07, 08 or 09.',
      name: 'Enter your name (2 to 80 characters).',
      start: 'This time can no longer be booked. Please choose another.',
      server: 'Something went wrong. Please try again.',
    },
    day: 'Day',
    serviceLabel: 'Service',
    timeLabel: 'Time',
    nobody: 'No bookings yet.',
    customer: 'Customer',
    status: 'Status',
    statusCancelled: 'Cancelled',
    statusBooked: 'Booked',
    footer: 'A CZsoft demo. Data is kept in a SQLite file on the machine running it.',
  },
}

const ZONE = 'Asia/Ho_Chi_Minh'
const state = {
  lang: navigator.language.toLowerCase().startsWith('vi') ? 'vi' : 'en',
  view: 'book',
  clinic: null,
  service: null,
  date: null,
  slots: [],
  slot: null,
  name: '',
  phone: '',
  booking: null,
  cancelled: false,
  error: '',
  scheduleDate: null,
  schedule: null,
}

const app = document.querySelector('#app')
const t = () => STRINGS[state.lang]
const esc = (text) => String(text).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`)
const locale = () => (state.lang === 'vi' ? 'vi-VN' : 'en-GB')
const fmt = (time, options) => new Intl.DateTimeFormat(locale(), { timeZone: ZONE, ...options }).format(time)
const clock = (time) => fmt(time, { hour: '2-digit', minute: '2-digit', hour12: false })
const dayLabel = (date) => fmt(Date.parse(`${date}T12:00:00+07:00`), { weekday: 'short', day: '2-digit', month: '2-digit' })
const longDay = (time) => fmt(time, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' })
const money = (n) => (state.lang === 'vi' ? `${n.toLocaleString('vi-VN')} ₫` : `${n.toLocaleString('en-US')} VND`)
const service = (id) => state.clinic.services.find((s) => s.id === id)

async function api(path, options) {
  const response = await fetch(path, options)
  return { status: response.status, body: await response.json() }
}

async function loadSlots() {
  state.slots = []
  state.slot = null
  if (!state.service || !state.date) return
  const { body } = await api(`/api/slots?service=${state.service}&date=${state.date}`)
  state.slots = body.slots ?? []
}

async function loadSchedule() {
  state.scheduleDate ??= state.clinic.dates.find((d) => d.open)?.date
  state.schedule = (await api(`/api/schedule?date=${state.scheduleDate}`)).body
}

function bookView() {
  const s = t()
  if (state.booking) {
    const b = state.booking
    return `<section class="panel confirm" aria-live="polite">
      <h2 tabindex="-1">${state.cancelled ? s.cancelled : `✓ ${s.booked}`}</h2>
      <dl class="facts">
        <dt>${s.code}</dt><dd class="code">${esc(b.code)}</dd>
        <dt>${s.serviceLabel}</dt><dd>${esc(service(b.service).name[state.lang])}</dd>
        <dt>${s.day}</dt><dd>${esc(longDay(b.start))}, ${clock(b.start)}–${clock(b.end)}</dd>
        <dt>${s.with}</dt><dd>${esc(b.staff)}</dd>
      </dl>
      <div class="actions">
        ${state.cancelled ? '' : `<a class="button" href="/api/bookings/${b.code}.ics">${s.addCalendar}</a><button class="button secondary" data-action="cancel">${s.cancel}</button>`}
        <button class="link" data-action="again">${s.again}</button>
      </div>
    </section>`
  }
  const morning = state.slots.filter((time) => Number(clock(time).slice(0, 2)) < 12)
  const afternoon = state.slots.filter((time) => !morning.includes(time))
  const slotButtons = (list) =>
    list.map((time) => `<button class="chip" data-slot="${time}" aria-pressed="${state.slot === time}">${clock(time)}</button>`).join('')
  return `
    <section class="panel">
      <h2>${s.service}</h2>
      <div class="choices">${state.clinic.services
        .map(
          (sv) => `<button class="choice" data-service="${sv.id}" aria-pressed="${state.service === sv.id}">
            <strong>${esc(sv.name[state.lang])}</strong><span class="muted">${s.minutes(sv.minutes)} · ${money(sv.price)}</span></button>`,
        )
        .join('')}</div>
    </section>
    <section class="panel">
      <h2>${s.date}</h2>
      <div class="actions">${state.clinic.dates
        .map((d) => `<button class="chip" data-date="${d.date}" aria-pressed="${state.date === d.date}" ${d.open ? '' : 'disabled'}>${dayLabel(d.date)}${d.open ? '' : ` · ${s.closed}`}</button>`)
        .join('')}</div>
    </section>
    <section class="panel">
      <h2>${s.time}</h2>
      ${
        !state.service || !state.date
          ? `<p class="muted">${s.pickFirst}</p>`
          : state.slots.length === 0
            ? `<p class="warn">${s.noSlots}</p>`
            : `${morning.length ? `<h3>${s.morning}</h3><div class="actions">${slotButtons(morning)}</div>` : ''}
               ${afternoon.length ? `<h3>${s.afternoon}</h3><div class="actions">${slotButtons(afternoon)}</div>` : ''}`
      }
    </section>
    <section class="panel">
      <h2>${s.details}</h2>
      <form id="form" novalidate>
        <label for="name">${s.name}</label>
        <input id="name" name="name" autocomplete="name" value="${esc(state.name)}" required />
        <label for="phone">${s.phone}</label>
        <input id="phone" name="phone" type="tel" inputmode="tel" autocomplete="tel" value="${esc(state.phone)}" required />
        ${state.error ? `<p class="bad" role="alert" tabindex="-1">${state.error}</p>` : ''}
        <div class="actions"><button class="button" ${state.slot ? '' : 'disabled'}>${state.slot ? s.submit(`${clock(state.slot)}, ${dayLabel(state.date)}`) : s.book}</button></div>
      </form>
    </section>`
}

function staffView() {
  const s = t()
  const open = state.clinic.dates.filter((d) => d.open)
  return `<section class="panel">
    <div class="actions">${open
      .map((d) => `<button class="chip" data-schedule="${d.date}" aria-pressed="${state.scheduleDate === d.date}">${dayLabel(d.date)}</button>`)
      .join('')}</div>
    ${(state.schedule?.staff ?? [])
      .map(
        (person) => `<h3>${esc(person.name)}</h3>${
          person.bookings.length === 0
            ? `<p class="muted">${s.nobody}</p>`
            : `<div class="scroll"><table><thead><tr><th>${s.timeLabel}</th><th>${s.serviceLabel}</th><th>${s.customer}</th><th>${s.phone}</th><th>${s.code}</th><th>${s.status}</th></tr></thead><tbody>
              ${person.bookings
                .map(
                  (b) => `<tr class="${b.cancelled ? 'muted' : ''}"><td class="nowrap">${clock(b.start)}–${clock(b.end)}</td><td>${esc(service(b.service).name[state.lang])}</td><td>${esc(b.name)}</td><td class="nowrap">${esc(b.phone)}</td><td><code>${esc(b.code)}</code></td><td>${b.cancelled ? s.statusCancelled : s.statusBooked}</td></tr>`,
                )
                .join('')}</tbody></table></div>`
        }`,
      )
      .join('')}
  </section>`
}

function render() {
  const s = t()
  document.documentElement.lang = state.lang
  app.innerHTML = `
    <header class="top">
      <p class="brand">CZsoft · demo</p>
      <button class="link" data-action="lang">${state.lang === 'vi' ? 'English' : 'Tiếng Việt'}</button>
    </header>
    <h1>${s.title}</h1>
    <p class="lede">${s.lede}</p>
    <p class="muted">${esc(state.clinic.name)} · ${esc(state.clinic.address)}</p>
    <p class="notice">${s.notice}</p>
    <div class="actions tabs">
      <button class="chip" data-view="book" aria-pressed="${state.view === 'book'}">${s.book}</button>
      <button class="chip" data-view="staff" aria-pressed="${state.view === 'staff'}">${s.staff}</button>
    </div>
    ${state.view === 'book' ? bookView() : staffView()}
    <footer class="foot">${s.footer}</footer>`
}

app.addEventListener('click', async (event) => {
  const el = event.target.closest('button')
  if (!el || el.form) return
  const d = el.dataset
  if (d.action === 'lang') state.lang = state.lang === 'vi' ? 'en' : 'vi'
  else if (d.view) {
    state.view = d.view
    if (d.view === 'staff') await loadSchedule()
  } else if (d.service) {
    state.service = d.service
    await loadSlots()
  } else if (d.date) {
    state.date = d.date
    await loadSlots()
  } else if (d.slot) {
    state.slot = Number(d.slot)
    state.error = ''
  } else if (d.schedule) {
    state.scheduleDate = d.schedule
    await loadSchedule()
  } else if (d.action === 'cancel') {
    if ((await api(`/api/bookings/${state.booking.code}/cancel`, { method: 'POST' })).status === 200) state.cancelled = true
  } else if (d.action === 'again') {
    Object.assign(state, { booking: null, cancelled: false, slot: null })
    await loadSlots()
  }
  render()
})

app.addEventListener('input', (event) => {
  if (event.target.name === 'name' || event.target.name === 'phone') state[event.target.name] = event.target.value
})

app.addEventListener('submit', async (event) => {
  event.preventDefault()
  if (!state.slot) return
  const { status, body } = await api('/api/bookings', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ service: state.service, start: state.slot, name: state.name, phone: state.phone }),
  })
  if (status === 201) {
    state.booking = body
    state.error = ''
  } else {
    state.error = t().errors[body.error] ?? t().errors.server
    if (body.error === 'taken' || body.error === 'start') await loadSlots()
  }
  render()
  document.querySelector('[role=alert], .confirm h2')?.focus?.()
})

state.clinic = (await api('/api/clinic')).body
render()
