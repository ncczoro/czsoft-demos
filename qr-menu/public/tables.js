// A sheet of table QR codes to print. Each links to the guest page with that table's key.
import { esc, header, lang, t } from './common.js'

const app = document.querySelector('#app')
const data = await (await fetch('/api/tables')).json()

function render() {
  const s = t()
  app.innerHTML = `${header(s.tables, data.restaurant)}
    <p class="lede">${s.tablesHelp}</p>
    <p><a href="/kitchen.html">${s.kitchenLink}</a></p>
    <div class="qr-grid">${data.tables
      .map((table) => `<a class="qr-card" href="${esc(table.link)}"><span class="qr">${table.svg}</span><strong>${s.table(table.table)}</strong></a>`)
      .join('')}</div>`
}

app.addEventListener('click', (event) => {
  if (event.target.closest('[data-action=lang]')) {
    lang.value = lang.value === 'vi' ? 'en' : 'vi'
    render()
  }
})

render()
