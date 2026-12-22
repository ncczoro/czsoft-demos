// The guest's page, opened from the QR code on the table.
import { esc, header, lang, live, money, t } from './common.js'

const params = new URLSearchParams(location.search)
const table = Number(params.get('table'))
const key = params.get('key') ?? ''
const state = { restaurant: '', menu: [], soldOut: [], cart: {}, notes: {}, orders: [], message: '', error: '', online: true }
const app = document.querySelector('#app')

const dish = (id) => state.menu.find((d) => d.id === id)
const cartLines = () => Object.entries(state.cart).filter(([, n]) => n > 0)
const cartTotal = () => cartLines().reduce((sum, [id, n]) => sum + n * dish(id).price, 0)

function render() {
  const s = t()
  if (!table || !key) {
    app.innerHTML = `${header(s.table('?'), state.restaurant)}<p class="lede">${s.scan}</p><p class="muted">${s.scanDemo}</p>
      <p><a href="/tables.html">${s.tablesLink}</a> · <a href="/kitchen.html">${s.kitchenLink}</a></p>`
    return
  }
  const count = cartLines().reduce((sum, [, n]) => sum + n, 0)
  app.innerHTML = `${header(s.table(table), state.restaurant)}
    <p class="notice">${s.sample}</p>
    ${['main', 'side', 'drink']
      .map(
        (category) => `<section class="panel"><h2>${s.categories[category]}</h2><ul class="dishes">
        ${state.menu
          .filter((d) => d.category === category)
          .map((d) => {
            const out = state.soldOut.includes(d.id)
            const n = state.cart[d.id] ?? 0
            return `<li class="dish ${out ? 'out' : ''}">
              <div><strong>${esc(d.name[lang.value])}</strong><span class="muted">${out ? s.soldOut : money(d.price)}</span></div>
              <div class="stepper">
                ${n > 0 ? `<button class="round" data-remove="${d.id}" aria-label="${s.remove}: ${esc(d.name[lang.value])}">−</button><span aria-live="polite">${n}</span>` : ''}
                <button class="round" data-add="${d.id}" ${out ? 'disabled' : ''} aria-label="${s.add}: ${esc(d.name[lang.value])}">+</button>
              </div>
              ${n > 0 ? `<label class="visually-hidden" for="note-${d.id}">${s.note}</label><input id="note-${d.id}" data-note="${d.id}" maxlength="60" placeholder="${s.notePlaceholder}" value="${esc(state.notes[d.id] ?? '')}" />` : ''}
            </li>`
          })
          .join('')}</ul></section>`,
      )
      .join('')}
    <section class="panel">
      <h2>${s.yourOrders}</h2>
      ${state.orders.length === 0 ? `<p class="muted">${s.noOrders}</p>` : ''}
      <ul class="orders">${state.orders
        .slice()
        .reverse()
        .map(
          (o) => `<li><div class="order-head"><strong>#${o.id}</strong><span class="pill ${o.status === 'ready' ? 'ok' : o.status === 'served' ? '' : 'warn'}">${s.status[o.status]}</span></div>
          <p class="muted small">${o.lines.map((l) => `${l.quantity} × ${esc(dish(l.dishId)?.name[lang.value] ?? l.dishId)}${l.note ? ` (${esc(l.note)})` : ''}`).join(', ')} · ${money(o.total)}</p></li>`,
        )
        .join('')}</ul>
    </section>
    <div class="cartbar">
      <p class="${state.error ? 'bad' : 'muted'}" role="status">${state.error || state.message || (count ? '' : s.nothing)}${state.online ? '' : ` ${s.offline}`}</p>
      <button class="button" data-action="send" ${count ? '' : 'disabled'}>${count ? s.send(count, money(cartTotal())) : s.sendEmpty}</button>
    </div>`
}

app.addEventListener('click', async (event) => {
  const el = event.target.closest('button')
  if (!el) return
  const d = el.dataset
  state.message = ''
  state.error = ''
  if (d.action === 'lang') lang.value = lang.value === 'vi' ? 'en' : 'vi'
  else if (d.add) state.cart[d.add] = (state.cart[d.add] ?? 0) + 1
  else if (d.remove) state.cart[d.remove] = Math.max(0, (state.cart[d.remove] ?? 0) - 1)
  else if (d.action === 'send') {
    const items = cartLines().map(([dishId, quantity]) => ({ dishId, quantity, note: state.notes[dishId] ?? '' }))
    const response = await fetch('/api/orders', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ table, key, items }) })
    const body = await response.json()
    if (response.status === 201) {
      state.cart = {}
      state.notes = {}
      state.message = t().sent
      if (!state.orders.some((o) => o.id === body.id)) state.orders.push(body)
    } else state.error = t().errors[body.error] ?? t().errors.default
  }
  const focused = document.activeElement?.dataset?.add ?? document.activeElement?.dataset?.remove
  render()
  if (focused) document.querySelector(`[data-add="${focused}"]`)?.focus()
})

app.addEventListener('input', (event) => {
  if (event.target.dataset.note) state.notes[event.target.dataset.note] = event.target.value
})

async function start() {
  const menu = await (await fetch('/api/menu')).json()
  Object.assign(state, { restaurant: menu.restaurant, menu: menu.menu, soldOut: menu.soldOut })
  if (table && key) {
    const response = await fetch(`/api/table?table=${table}&key=${encodeURIComponent(key)}`)
    if (response.status !== 200) {
      state.error = t().errors.table
      render()
      return
    }
    state.orders = (await response.json()).orders
    live(
      `/api/events?table=${table}&key=${encodeURIComponent(key)}`,
      (name, data) => {
        if (name === 'menu') state.soldOut = data.soldOut
        else {
          const i = state.orders.findIndex((o) => o.id === data.id)
          if (i >= 0) state.orders[i] = data
          else state.orders.push(data)
        }
        if (document.activeElement?.dataset?.note) return // do not interrupt typing a note
        render()
      },
      (online) => {
        state.online = online
        render()
      },
    )
  }
  render()
}

start()
