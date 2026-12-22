// The kitchen screen: new orders appear by themselves; one tap moves an order to the next column.
import { esc, header, lang, live, t } from './common.js'

const state = { restaurant: '', menu: [], orders: [], soldOut: [], online: false, offset: 0 }
const app = document.querySelector('#app')
const dish = (id) => state.menu.find((d) => d.id === id)

function render() {
  const s = t()
  const now = Date.now() + state.offset
  app.innerHTML = `${header(s.kitchen, state.restaurant)}
    <p class="muted"><span class="dot ${state.online ? 'on' : ''}"></span>${state.online ? s.live : s.offline}</p>
    <div class="board">${['new', 'cooking', 'ready']
      .map((status) => {
        const orders = state.orders.filter((o) => o.status === status)
        return `<section class="panel column"><h2>${s.columns[status]} <span class="muted">${orders.length}</span></h2>
          ${orders.length === 0 ? `<p class="muted">${s.empty}</p>` : ''}
          ${orders
            .map(
              (o) => `<article class="ticket">
              <div class="order-head"><strong>${s.table(o.table)}</strong><span class="muted small">#${o.id} · ${s.minutes(Math.floor((now - o.createdAt) / 60_000))}</span></div>
              <ul>${o.lines.map((l) => `<li><strong>${l.quantity} ×</strong> ${esc(dish(l.dishId)?.name[lang.value] ?? l.dishId)}${l.note ? `<br /><span class="warn small">${esc(l.note)}</span>` : ''}</li>`).join('')}</ul>
              <button class="button ${status === 'ready' ? 'secondary' : ''}" data-order="${o.id}" data-next="${{ new: 'cooking', cooking: 'ready', ready: 'served' }[status]}">${s.next[status]}</button>
            </article>`,
            )
            .join('')}
        </section>`
      })
      .join('')}</div>
    <section class="panel"><h2>${s.soldOutTitle}</h2><div class="actions">${state.menu
      .map((d) => `<button class="chip" data-dish="${d.id}" aria-pressed="${state.soldOut.includes(d.id)}">${esc(d.name[lang.value])}</button>`)
      .join('')}</div></section>`
}

async function refresh() {
  const data = await (await fetch('/api/kitchen')).json()
  state.orders = data.orders
  state.soldOut = data.soldOut
  state.offset = data.now - Date.now()
  render()
}

app.addEventListener('click', async (event) => {
  const el = event.target.closest('button')
  if (!el) return
  if (el.dataset.action === 'lang') {
    lang.value = lang.value === 'vi' ? 'en' : 'vi'
    render()
  } else if (el.dataset.order) {
    el.disabled = true
    await fetch(`/api/orders/${el.dataset.order}/status`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ status: el.dataset.next }) })
  } else if (el.dataset.dish) {
    await fetch(`/api/menu/${el.dataset.dish}`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ soldOut: !state.soldOut.includes(el.dataset.dish) }) })
  }
})

const menu = await (await fetch('/api/menu')).json()
state.restaurant = menu.restaurant
state.menu = menu.menu
await refresh()
live('/api/events?kitchen=1', () => refresh(), (online) => {
  state.online = online
  if (online) refresh()
  else render()
})
setInterval(render, 30_000)
