import './style.css'
import { renderSVG } from 'uqr'
import { money, STRINGS, type Lang } from './i18n.ts'
import { BANKS, checkPayment, makePayment, NOTE_MAX, PaymentError, toTransferNote, type CheckResult } from './payment.ts'
import { ORDER, ORDER_NOTE, SHOP } from './shop.ts'

let lang: Lang = navigator.language.toLowerCase().startsWith('vi') ? 'vi' : 'en'
const form = { bankBin: SHOP.account.bankBin, number: SHOP.account.number, amount: String(ORDER.amount), note: ORDER_NOTE }
let checked: { source: string; result: CheckResult } | undefined

const app = document.querySelector<HTMLElement>('#app')!
const esc = (text: string) => text.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`)

function payment(): { payload?: string; error?: string } {
  try {
    return { payload: makePayment({ bankBin: form.bankBin, number: form.number }, Number(form.amount), form.note) }
  } catch (error) {
    if (error instanceof PaymentError) return { error: STRINGS[lang].errors[error.code] }
    throw error
  }
}

function checkHtml(): string {
  if (!checked) return ''
  const t = STRINGS[lang]
  const { reading, findings } = checked.result
  const rows = reading
    ? `<dl class="reading">
        <dt>${t.reads}</dt><dd>${esc(reading.bank?.shortName ?? t.unknownBank)} · ${esc(reading.account ?? '')}</dd>
        <dt>${t.amount}</dt><dd>${reading.amount === undefined ? t.none : money(reading.amount, lang)}</dd>
        <dt>${t.note}</dt><dd>${esc(reading.note ?? t.none)}</dd>
        <dt>${t.kind}</dt><dd>${reading.dynamic ? t.dynamic : t.static}</dd>
      </dl>`
    : ''
  const list = !reading && !findings.length
    ? ''
    : findings.length
    ? `<ul class="findings">${findings.map((f) => `<li class="${f.severity === 'error' ? 'bad' : 'warn'}">${t.findings[f.code]}</li>`).join('')}</ul>`
    : `<p class="ok">✓ ${t.allGood}</p>`
  return `<div class="result" aria-live="polite"><p class="muted">${esc(checked.source)}</p>${list}${rows}</div>`
}

function render(): void {
  const t = STRINGS[lang]
  const { payload, error } = payment()
  const amount = Number(form.amount)
  const active = document.activeElement as HTMLInputElement | null
  const focused = active?.id
  const caret = active instanceof HTMLInputElement && active.type !== 'file' ? active.selectionStart : null
  app.innerHTML = `
    <header class="top">
      <p class="brand">CZsoft · demo</p>
      <button class="link" data-action="lang">${lang === 'vi' ? 'English' : 'Tiếng Việt'}</button>
    </header>
    <h1>${t.title}</h1>
    <p class="lede">${t.lede}</p>
    <p class="notice">${t.sample}</p>
    <div class="grid">
      <section class="panel">
        <h2>${t.order} ${ORDER.code}</h2>
        <p class="muted">${SHOP.name}</p>
        <table class="items"><tbody>
          ${ORDER.items.map((item) => `<tr><td>${item.name[lang]} × ${item.quantity}</td><td class="num">${money(item.quantity * item.price, lang)}</td></tr>`).join('')}
          <tr class="sum"><td>${t.total}</td><td class="num">${money(ORDER.amount, lang)}</td></tr>
        </tbody></table>
        <h3>${t.account}</h3>
        <label for="bank">${t.bank}</label>
        <select id="bank" data-field="bankBin">${BANKS.map((bank) => `<option value="${bank.bin}"${bank.bin === form.bankBin ? ' selected' : ''}>${esc(bank.shortName)} · ${esc(bank.name)}</option>`).join('')}</select>
        <label for="number">${t.number}</label>
        <input id="number" data-field="number" value="${esc(form.number)}" inputmode="numeric" autocomplete="off" />
        <label for="amount">${t.amount}</label>
        <input id="amount" data-field="amount" value="${esc(form.amount)}" inputmode="numeric" autocomplete="off" />
        <label for="note">${t.note}</label>
        <input id="note" data-field="note" value="${esc(form.note)}" autocomplete="off" />
        <p class="muted small">${t.noteHelp(NOTE_MAX)} <code>${esc(toTransferNote(form.note)) || '—'}</code></p>
      </section>
      <section class="panel pay">
        <h2>${t.pay}</h2>
        ${
          payload
            ? `<div class="qr">${renderSVG(payload, { ecc: 'M', border: 2, pixelSize: 8 })}</div>
               <p class="big">${Number.isFinite(amount) ? money(amount, lang) : ''}</p>
               <p class="muted small">${t.payHelp}</p>
               <div class="actions">
                 <button class="button secondary" data-action="copy">${t.copy}</button>
                 <button class="button secondary" data-action="download">${t.download}</button>
               </div>
               <p class="payload"><code>${esc(payload)}</code></p>`
            : `<p class="bad" role="alert">${error}</p>`
        }
      </section>
    </div>
    <section class="panel">
      <h2>${t.check}</h2>
      <p class="muted">${t.checkHelp}</p>
      <div class="actions"><span class="muted">${t.samples}</span>
        ${(['shop', 'sticker', 'edited', 'static'] as const).map((name) => `<button class="chip" data-sample="${name}">${t.sampleNames[name]}</button>`).join('')}
      </div>
      <div class="actions">
        <label class="button secondary" for="file">${t.upload}</label>
        <input id="file" class="visually-hidden" type="file" accept="image/*" />
      </div>
      <label for="pasted">${t.paste}</label>
      <div class="row"><input id="pasted" autocomplete="off" /><button class="button" data-action="check">${t.checkButton}</button></div>
      ${checkHtml()}
    </section>`
  const again = focused ? (document.getElementById(focused) as HTMLInputElement | null) : null
  again?.focus()
  if (again && caret !== null) again.setSelectionRange(caret, caret)
}

function check(source: string, text: string | null): void {
  const expected = { account: { bankBin: form.bankBin, number: form.number }, amount: Number(form.amount), orderCode: ORDER.code }
  checked = text
    ? { source, result: checkPayment(text, expected) }
    : { source: `${source}: ${STRINGS[lang].noQr}`, result: { findings: [] } }
  render()
}

async function scan(url: string): Promise<string | null> {
  const image = new Image()
  image.src = url
  await image.decode()
  const scale = Math.max(1, 600 / Math.max(image.naturalWidth || 600, 1))
  const canvas = document.createElement('canvas')
  canvas.width = Math.round((image.naturalWidth || 600) * scale)
  canvas.height = Math.round((image.naturalHeight || 600) * scale)
  const context = canvas.getContext('2d', { willReadFrequently: true })!
  context.fillStyle = '#fff'
  context.fillRect(0, 0, canvas.width, canvas.height)
  context.drawImage(image, 0, 0, canvas.width, canvas.height)
  const pixels = context.getImageData(0, 0, canvas.width, canvas.height)
  // The QR reader is loaded only when a code is checked, so the payment page itself stays small.
  const { default: jsQR } = await import('jsqr')
  return jsQR(pixels.data, pixels.width, pixels.height)?.data ?? null
}

app.addEventListener('input', (event) => {
  const target = event.target as HTMLInputElement
  const field = target.dataset.field as keyof typeof form | undefined
  if (!field) return
  form[field] = target.value
  checked = undefined
  render()
})

app.addEventListener('change', async (event) => {
  const target = event.target as HTMLInputElement
  if (target.id !== 'file' || !target.files?.[0]) return
  const file = target.files[0]
  const url = URL.createObjectURL(file)
  try {
    check(file.name, await scan(url))
  } finally {
    URL.revokeObjectURL(url)
  }
})

app.addEventListener('click', async (event) => {
  const target = (event.target as HTMLElement).closest<HTMLElement>('button')
  if (!target) return
  const t = STRINGS[lang]
  if (target.dataset.action === 'lang') {
    lang = lang === 'vi' ? 'en' : 'vi'
    document.documentElement.lang = lang
    render()
  } else if (target.dataset.action === 'copy') {
    await navigator.clipboard.writeText(payment().payload ?? '')
    target.textContent = t.copied
  } else if (target.dataset.action === 'download') {
    const svg = renderSVG(payment().payload ?? '', { ecc: 'M', border: 4, pixelSize: 10 })
    const url = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }))
    Object.assign(document.createElement('a'), { href: url, download: `vietqr-${ORDER.code}.svg` }).click()
    URL.revokeObjectURL(url)
  } else if (target.dataset.action === 'check') {
    const text = document.querySelector<HTMLInputElement>('#pasted')!.value
    check(t.paste, text.trim() || null)
  } else if (target.dataset.sample) {
    const name = target.dataset.sample as keyof typeof t.sampleNames
    check(t.sampleNames[name], await scan(`${import.meta.env.BASE_URL}samples/${name}.svg`))
  }
})

document.documentElement.lang = lang
render()
