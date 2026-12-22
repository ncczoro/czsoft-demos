// Staff page: approve or reject refund requests, see hand-offs and every tool call. Plain JavaScript.
import { esc, getLang, money, time, toggleLang } from './common.js'

const STRINGS = {
  vi: {
    title: 'Duyệt hoàn tiền',
    lede: 'Trợ lý chỉ gửi yêu cầu. Tiền chỉ được hoàn khi một nhân viên bấm duyệt ở đây; không công cụ nào của trợ lý làm được việc này.',
    notice: 'Dữ liệu mẫu. Duyệt ở đây chỉ đổi trạng thái; bản thật sẽ gọi cổng thanh toán.',
    back: 'Về trang khách',
    refunds: 'Yêu cầu hoàn tiền',
    none: 'Chưa có yêu cầu nào.',
    order: 'Đơn',
    lines: 'Dòng',
    amount: 'Số tiền',
    reason: 'Lý do',
    status: 'Trạng thái',
    statuses: { pending: 'Chờ duyệt', approved: 'Đã duyệt', rejected: 'Từ chối' },
    approve: 'Duyệt',
    reject: 'Từ chối',
    tickets: 'Khách cần nhân viên',
    noTickets: 'Chưa có.',
    audit: 'Nhật ký công cụ',
    noAudit: 'Chưa có thao tác nào.',
    at: 'Lúc',
    tool: 'Công cụ',
    args: 'Tham số',
    outcome: 'Kết quả',
    reset: 'Đặt lại dữ liệu mẫu',
    language: 'English',
  },
  en: {
    title: 'Refund approvals',
    lede: 'The agent only sends requests. Money goes back only when a staff member approves it here; none of the agent’s tools can do this.',
    notice: 'Sample data. Approving here only changes the status; a real system would call the payment gateway.',
    back: 'Back to the customer page',
    refunds: 'Refund requests',
    none: 'No requests yet.',
    order: 'Order',
    lines: 'Lines',
    amount: 'Amount',
    reason: 'Reason',
    status: 'Status',
    statuses: { pending: 'Waiting', approved: 'Approved', rejected: 'Rejected' },
    approve: 'Approve',
    reject: 'Reject',
    tickets: 'Customers asking for a person',
    noTickets: 'None yet.',
    audit: 'Tool log',
    noAudit: 'Nothing yet.',
    at: 'At',
    tool: 'Tool',
    args: 'Arguments',
    outcome: 'Outcome',
    reset: 'Reset the sample data',
    language: 'Tiếng Việt',
  },
}

const app = document.querySelector('#app')
let data = { refunds: [], tickets: [], audit: [] }

function render() {
  const t = STRINGS[getLang()]
  app.innerHTML = `
    <header class="top">
      <p class="brand">${t.title}</p>
      <div class="row"><a href="/?lang=${getLang()}">${t.back}</a>
      <button class="link" id="lang" type="button" lang="${getLang() === 'vi' ? 'en' : 'vi'}">${t.language}</button></div>
    </header>
    <h1>${t.title}</h1>
    <p class="lede">${t.lede}</p>
    <p class="notice">${t.notice}</p>
    <section class="panel" aria-labelledby="r-h"><h2 id="r-h">${t.refunds}</h2>
      ${
        data.refunds.length
          ? `<div class="scroll"><table><thead><tr><th>#</th><th>${t.order}</th><th>${t.lines}</th><th class="num">${t.amount}</th><th>${t.reason}</th><th>${t.status}</th><th></th></tr></thead><tbody>
        ${data.refunds
          .map(
            (r) => `<tr><td>${r.id}</td><td>${r.orderCode}</td><td>${r.lines.join(', ')}</td><td class="num">${money(r.amount)}</td><td>${esc(r.reason)}</td>
          <td><span class="pill ${r.status === 'approved' ? 'ok' : r.status === 'rejected' ? 'bad' : 'warn'}">${t.statuses[r.status]}</span></td>
          <td>${r.status === 'pending' ? `<div class="row"><button class="button" data-decide="approve" data-id="${r.id}">${t.approve}</button><button class="button secondary" data-decide="reject" data-id="${r.id}">${t.reject}</button></div>` : ''}</td></tr>`,
          )
          .join('')}</tbody></table></div>`
          : `<p class="muted">${t.none}</p>`
      }
    </section>
    <section class="panel" aria-labelledby="t-h"><h2 id="t-h">${t.tickets}</h2>
      ${data.tickets.length ? `<ul>${data.tickets.map((k) => `<li><span class="muted nowrap">${time(k.createdAt)}</span> ${esc(k.summary)}</li>`).join('')}</ul>` : `<p class="muted">${t.noTickets}</p>`}
    </section>
    <section class="panel" aria-labelledby="a-h"><h2 id="a-h">${t.audit}</h2>
      ${
        data.audit.length
          ? `<div class="scroll"><table><thead><tr><th>${t.at}</th><th>${t.tool}</th><th>${t.args}</th><th>${t.outcome}</th></tr></thead><tbody>
        ${data.audit.map((a) => `<tr><td class="nowrap">${time(a.at)}</td><td><code>${esc(a.tool)}</code></td><td><code class="args">${esc(JSON.stringify(a.args))}</code></td><td>${esc(a.outcome)}</td></tr>`).join('')}
        </tbody></table></div>`
          : `<p class="muted">${t.noAudit}</p>`
      }
    </section>
    <div class="actions"><button class="button secondary" id="reset" type="button">${t.reset}</button></div>`
}

async function load() {
  data = await (await fetch('/api/staff')).json()
  render()
}

app.addEventListener('click', async (event) => {
  const button = event.target.closest('[data-decide]')
  if (button) {
    button.disabled = true
    await fetch(`/api/refunds/${button.dataset.id}/${button.dataset.decide}`, { method: 'POST' })
    return load()
  }
  if (event.target.id === 'reset') {
    await fetch('/api/reset', { method: 'POST' })
    return load()
  }
  if (event.target.id === 'lang') {
    toggleLang()
    render()
    document.querySelector('#lang').focus()
  }
})

await load()
