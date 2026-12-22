import './style.css'
import { checkInvoice, findDuplicates, type Finding } from './check.ts'
import { toCsv } from './csv.ts'
import { describe, money, STRINGS, type Lang } from './i18n.ts'
import { InvoiceError, readInvoice, type Invoice } from './invoice.ts'

interface Row {
  file: string
  invoice?: Invoice
  error?: string
  findings: Finding[]
}

let lang: Lang = navigator.language.toLowerCase().startsWith('vi') ? 'vi' : 'en'
let rows: Row[] = []
let selected = 0

const app = document.querySelector<HTMLElement>('#app')!

function parse(file: string, xml: string): Row {
  const doc = new DOMParser().parseFromString(xml, 'application/xml')
  if (doc.getElementsByTagName('parsererror').length > 0) return { file, error: 'XML', findings: [] }
  try {
    const invoice = readInvoice(doc, file)
    return { file, invoice, findings: checkInvoice(invoice) }
  } catch (error) {
    return { file, error: error instanceof InvoiceError ? error.message : String(error), findings: [] }
  }
}

function markDuplicates(): void {
  const read = rows.filter((row) => row.invoice)
  const duplicates = findDuplicates(read.map((row) => row.invoice!))
  for (const row of read) row.findings = row.findings.filter((finding) => finding.code !== 'duplicate')
  for (const [index, first] of duplicates) {
    read[index].findings.push({ code: 'duplicate', severity: 'error', where: read[first].file })
  }
}

async function add(files: { name: string; text: () => Promise<string> }[]): Promise<void> {
  for (const file of files) rows.push(parse(file.name, await file.text()))
  markDuplicates()
  render()
}

async function loadSamples(): Promise<void> {
  const base = `${import.meta.env.BASE_URL}samples/`
  const names: string[] = await (await fetch(`${base}index.json`)).json()
  await add(names.map((name) => ({ name, text: async () => (await fetch(base + name)).text() })))
}

function status(row: Row): { label: string; tone: 'ok' | 'warn' | 'bad' } {
  const t = STRINGS[lang]
  if (row.error) return { label: t.unreadable, tone: 'bad' }
  if (row.findings.some((f) => f.code === 'duplicate')) return { label: t.duplicate, tone: 'bad' }
  const errors = row.findings.filter((f) => f.severity === 'error').length
  const warnings = row.findings.length - errors
  if (errors > 0) return { label: t.issues(errors), tone: 'bad' }
  if (warnings > 0) return { label: t.warnings(warnings), tone: 'warn' }
  return { label: t.ok, tone: 'ok' }
}

function exportCsv(): void {
  const data = rows.filter((row) => row.invoice).map((row) => ({ invoice: row.invoice!, status: status(row).label }))
  const url = URL.createObjectURL(new Blob([toCsv(data)], { type: 'text/csv;charset=utf-8' }))
  const link = Object.assign(document.createElement('a'), { href: url, download: 'hoa-don.csv' })
  link.click()
  URL.revokeObjectURL(url)
}

function esc(value: string | number): string {
  return String(value).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]!)
}

function details(row: Row): string {
  const t = STRINGS[lang]
  if (!row.invoice) return `<p class="bad">${esc(row.file)}: ${esc(row.error ?? '')}</p>`
  const inv = row.invoice
  const party = (label: string, p: Invoice['seller']) =>
    `<div><h3>${label}</h3><p>${esc(p.name)}<br><span class="muted">${t.taxCode} ${esc(p.taxCode)}</span><br><span class="muted">${esc(p.address)}</span></p></div>`
  return `
    <h2 id="details-title">${t.details}: ${esc(inv.symbol)} · ${esc(inv.number)}</h2>
    <div class="parties">${party(t.seller, inv.seller)}${party(t.buyer, inv.buyer)}
      <div><h3>${t.date}</h3><p>${esc(inv.date)}<br><span class="muted">${esc(inv.title)}</span><br><span class="muted">${esc(inv.paymentMethod)}</span></p></div>
    </div>
    <h3>${t.lines}</h3>
    <div class="scroll"><table>
      <thead><tr><th>#</th><th>${t.item}</th><th>${t.unit}</th><th class="num">${t.quantity}</th><th class="num">${t.unitPrice}</th><th class="num">${t.amount}</th><th>${t.rate}</th></tr></thead>
      <tbody>${inv.lines
        .map((line) => {
          const flagged = row.findings.some((f) => f.code === 'line-amount' && f.where === String(line.no))
          return `<tr${flagged ? ' class="flag"' : ''}><td>${line.no}</td><td>${esc(line.name)}</td><td>${esc(line.unit)}</td><td class="num">${line.quantity || ''}</td><td class="num">${line.unitPrice ? money(line.unitPrice, lang) : ''}</td><td class="num">${line.kind === '3' ? '−' : ''}${money(line.amount, lang)}</td><td>${esc(line.taxRate)}</td></tr>`
        })
        .join('')}</tbody>
    </table></div>
    <dl class="totals">
      ${inv.byRate.map((r) => `<div><dt>${t.rate} ${esc(r.taxRate)}</dt><dd>${money(r.amount, lang)} + ${money(r.tax, lang)}</dd></div>`).join('')}
      <div><dt>${t.beforeTax}</dt><dd>${money(inv.totals.beforeTax, lang)}</dd></div>
      <div><dt>${t.tax}</dt><dd>${money(inv.totals.tax, lang)}</dd></div>
      <div><dt>${t.total}</dt><dd><strong>${money(inv.totals.total, lang)} ${esc(inv.currency)}</strong></dd></div>
      <div class="wide"><dt>${t.inWords}</dt><dd>${esc(inv.totals.inWords)}</dd></div>
      <div class="wide"><dt>${t.signature}</dt><dd>${inv.signed ? t.signed : t.unsigned}</dd></div>
    </dl>
    <h3>${t.findings}</h3>
    ${
      row.findings.length === 0
        ? `<p class="ok">✓ ${t.allGood}</p>`
        : `<ul class="findings">${row.findings.map((f) => `<li class="${f.severity === 'error' ? 'bad' : 'warn'}">${esc(describe(lang, f))}</li>`).join('')}</ul>`
    }`
}

function render(): void {
  const t = STRINGS[lang]
  document.documentElement.lang = lang
  document.title = `${t.title} · CZsoft demo`
  const current = rows[selected]
  app.innerHTML = `
    <header class="top">
      <p class="brand">CZsoft <span class="muted">demo</span></p>
      <button type="button" class="link" data-action="lang">${t.language}</button>
    </header>
    <main>
      <h1>${t.title}</h1>
      <p class="lede">${t.lede}</p>
      <div class="drop" data-drop>
        <p>${t.drop} <label class="link">${t.choose}<input type="file" accept=".xml,application/xml,text/xml" multiple class="visually-hidden" data-input></label></p>
        <div class="actions">
          <button type="button" class="button" data-action="samples">${t.samples}</button>
          <button type="button" class="button secondary" data-action="export" ${rows.some((r) => r.invoice) ? '' : 'disabled'}>${t.export}</button>
          <button type="button" class="button secondary" data-action="clear" ${rows.length ? '' : 'disabled'}>${t.clear}</button>
        </div>
      </div>
      <section aria-labelledby="list-title">
        <h2 id="list-title">${t.invoices}</h2>
        ${
          rows.length === 0
            ? `<p class="muted">${t.empty}</p>`
            : `<div class="scroll"><table class="list">
          <thead><tr><th>${t.file}</th><th>${t.seller}</th><th>${t.symbol} / ${t.number}</th><th>${t.date}</th><th class="num">${t.total}</th><th>${t.status}</th></tr></thead>
          <tbody>${rows
            .map((row, i) => {
              const s = status(row)
              return `<tr${i === selected ? ' aria-current="true"' : ''}><td><button type="button" class="link" data-select="${i}">${esc(row.file)}</button></td><td>${esc(row.invoice?.seller.name ?? '')}</td><td>${esc(row.invoice ? `${row.invoice.symbol} / ${row.invoice.number}` : '')}</td><td class="nowrap">${esc(row.invoice?.date ?? '')}</td><td class="num">${row.invoice ? money(row.invoice.totals.total, lang) : ''}</td><td><span class="pill ${s.tone}">${s.label}</span></td></tr>`
            })
            .join('')}</tbody></table></div>`
        }
      </section>
      ${current ? `<section class="details" aria-labelledby="details-title">${details(current)}</section>` : ''}
    </main>
    <footer><p class="muted">${t.footer} <a href="https://czsoft.fyi">czsoft.fyi</a></p></footer>`
}

app.addEventListener('click', (event) => {
  const target = (event.target as HTMLElement).closest<HTMLElement>('[data-action], [data-select]')
  if (!target) return
  if (target.dataset.select) {
    selected = Number(target.dataset.select)
    render()
    document.querySelector('.details')?.scrollIntoView({ behavior: 'smooth', block: 'start' })
    return
  }
  const action = target.dataset.action
  if (action === 'lang') {
    lang = lang === 'vi' ? 'en' : 'vi'
    render()
  } else if (action === 'samples') {
    void loadSamples()
  } else if (action === 'export') {
    exportCsv()
  } else if (action === 'clear') {
    rows = []
    selected = 0
    render()
  }
})

app.addEventListener('change', (event) => {
  const input = event.target as HTMLInputElement
  if (input.matches('[data-input]') && input.files) void add([...input.files])
})

app.addEventListener('dragover', (event) => {
  if ((event.target as HTMLElement).closest('[data-drop]')) event.preventDefault()
})

app.addEventListener('drop', (event) => {
  if (!(event.target as HTMLElement).closest('[data-drop]')) return
  event.preventDefault()
  void add([...(event.dataTransfer?.files ?? [])].filter((file) => /\.xml$/i.test(file.name)))
})

render()
