// Search page. Plain JavaScript, no build step. Product names stay in Vietnamese: the shop is Vietnamese.
const STRINGS = {
  vi: {
    title: 'Tìm sản phẩm khi khách gõ không dấu',
    lede: 'Khách gõ “noi chien khong dau”, gõ sai chính tả, dùng từ miền Nam hay tả nhu cầu bằng lời của họ. Trang so sánh ba cách tìm trên cùng cửa hàng mẫu.',
    notice: (n) => `Dữ liệu mẫu: cửa hàng và ${n} sản phẩm là giả định.`,
    label: 'Tìm sản phẩm',
    placeholder: 'Ví dụ: may hut bui',
    examples: 'Thử',
    kinds: { 'no-accent': 'không dấu', typo: 'gõ sai', dialect: 'từ miền Nam', describe: 'tả nhu cầu', english: 'tiếng Anh' },
    methods: {
      plain: ['Tìm thông thường', 'Tên sản phẩm chứa đúng chuỗi khách gõ, như LIKE trong SQL.'],
      keyword: ['Từ khoá, không dấu', 'Bỏ dấu, chấp nhận gõ sai và gõ dở (MiniSearch).'],
      hybrid: ['Từ khoá và ngữ nghĩa', 'Thêm mô hình bge-m3 để hiểu ý, rồi trộn hai thứ hạng.'],
    },
    via: { keyword: 'từ khoá', semantic: 'gần nghĩa' },
    none: 'Không tìm thấy sản phẩm nào.',
    start: 'Gõ để tìm. Kết quả hiện ngay khi gõ.',
    ms: (ms) => `${ms < 1 ? ms.toFixed(2) : Math.round(ms)} ms`,
    semanticOff: 'Chưa bật tìm theo nghĩa, đang chỉ dùng từ khoá',
    error: 'Có lỗi, hãy thử lại.',
    count: (n) => `${n} kết quả theo cách kết hợp`,
    footer: 'Bản mẫu của CZsoft. Mô hình bge-m3 chạy trên máy này qua Ollama: từ khoá khách gõ không gửi ra ngoài.',
    language: 'English',
  },
  en: {
    title: 'Product search that copes with missing accents',
    lede: 'Customers type “noi chien khong dau” without accents, make typos, use southern words or describe what they need. The page compares three ways to search the same sample shop.',
    notice: (n) => `Sample data: the shop and its ${n} products are invented.`,
    label: 'Search products',
    placeholder: 'For example: may hut bui',
    examples: 'Try',
    kinds: { 'no-accent': 'no accents', typo: 'typo', dialect: 'southern word', describe: 'a need', english: 'English' },
    methods: {
      plain: ['Usual search', 'The product name contains exactly what was typed, like LIKE in SQL.'],
      keyword: ['Keywords, no accents', 'Ignores accents, allows typos and unfinished words (MiniSearch).'],
      hybrid: ['Keywords and meaning', 'Adds the bge-m3 model to understand intent, then merges both rankings.'],
    },
    via: { keyword: 'keyword', semantic: 'meaning' },
    none: 'No products found.',
    start: 'Type to search. Results update as you type.',
    ms: (ms) => `${ms < 1 ? ms.toFixed(2) : Math.round(ms)} ms`,
    semanticOff: 'Meaning search is off, using keywords only',
    error: 'Something went wrong. Please try again.',
    count: (n) => `${n} results from the combined search`,
    footer: 'A CZsoft demo. The bge-m3 model runs on this computer through Ollama: search terms are not sent anywhere else.',
    language: 'Tiếng Việt',
  },
}
const EXAMPLES = [
  ['noi chien khong dau', 'no-accent'],
  ['tai ngee bluetooth', 'typo'],
  ['bàn ủi hơi nước', 'dialect'],
  ['đồ dùng khi mất điện', 'describe'],
  ['hair dryer', 'english'],
]

const params = new URLSearchParams(location.search)
let lang = params.get('lang') ?? (navigator.language.toLowerCase().startsWith('vi') ? 'vi' : 'en')
if (!STRINGS[lang]) lang = 'vi'
let query = params.get('q') ?? ''
let results = null
let error = false
let shop = { shop: '', products: 0 }
let controller = null
let timer = 0
const app = document.querySelector('#app')

const esc = (value) =>
  String(value).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
const price = (n) => `${new Intl.NumberFormat(lang === 'vi' ? 'vi-VN' : 'en-US').format(n)} ₫`

function hitsHtml(block) {
  const t = STRINGS[lang]
  if (!block.hits.length) return `<p class="muted">${t.none}</p>`
  return `<ol class="hits">${block.hits
    .map(
      (h) => `<li>
        <span class="name">${esc(h.name)}</span>
        <span class="meta">${esc(h.categoryName[lang])} · <span class="nowrap">${price(h.price)}</span></span>
        ${h.via.filter((v) => t.via[v]).map((v) => `<span class="pill ${v === 'keyword' ? 'ok' : 'warn'}">${t.via[v]}</span>`).join(' ')}
      </li>`,
    )
    .join('')}</ol>`
}

function resultsHtml() {
  const t = STRINGS[lang]
  if (error) return `<p class="bad" role="alert">${t.error}</p>`
  if (!results) return `<p class="muted">${t.start}</p>`
  return `<div class="grid columns">${['plain', 'keyword', 'hybrid']
    .map((m) => {
      const [name, how] = t.methods[m]
      const block = results[m]
      return `<section class="panel" aria-labelledby="h-${m}">
        <div class="head"><h2 id="h-${m}">${name}</h2><span class="muted small nowrap">${t.ms(block.ms)}</span></div>
        <p class="muted small how">${how}</p>
        ${m === 'hybrid' && !block.semantic ? `<p class="warn small">${t.semanticOff}: ${esc(block.reason)}</p>` : ''}
        ${hitsHtml(block)}
      </section>`
    })
    .join('')}</div>`
}

function render() {
  const t = STRINGS[lang]
  document.documentElement.lang = lang
  app.innerHTML = `
    <header class="top">
      <p class="brand">${esc(shop.shop)}</p>
      <button class="link" id="lang" type="button" lang="${lang === 'vi' ? 'en' : 'vi'}">${t.language}</button>
    </header>
    <h1>${t.title}</h1>
    <p class="lede">${t.lede}</p>
    <p class="notice">${t.notice(shop.products)}</p>
    <div class="panel">
      <label for="q">${t.label}</label>
      <input id="q" type="search" autocomplete="off" spellcheck="false" maxlength="100" placeholder="${t.placeholder}" value="${esc(query)}" />
      <div class="actions examples"><span class="muted">${t.examples}:</span>
        ${EXAMPLES.map(
          ([q, kind]) => `<button class="chip" type="button" data-q="${esc(q)}" aria-pressed="${q === query}">${esc(q)} <span class="muted small">· ${t.kinds[kind]}</span></button>`,
        ).join('')}
      </div>
    </div>
    <p class="visually-hidden" role="status">${results && !error ? t.count(results.hybrid.hits.length) : ''}</p>
    <div id="results">${resultsHtml()}</div>
    <footer class="foot">${t.footer}</footer>`
}

function update() {
  const t = STRINGS[lang]
  document.querySelector('#results').innerHTML = resultsHtml()
  document.querySelector('[role="status"]').textContent = results && !error ? t.count(results.hybrid.hits.length) : ''
  for (const chip of document.querySelectorAll('[data-q]')) chip.setAttribute('aria-pressed', String(chip.dataset.q === query))
}

async function run() {
  const url = new URL(location.href)
  if (query.trim()) url.searchParams.set('q', query.trim())
  else url.searchParams.delete('q')
  history.replaceState(null, '', url)
  controller?.abort()
  if (!query.trim()) {
    results = null
    error = false
    return update()
  }
  controller = new AbortController()
  try {
    const response = await fetch(`/api/search?q=${encodeURIComponent(query.trim())}`, { signal: controller.signal })
    if (!response.ok) throw new Error(String(response.status))
    results = await response.json()
    error = false
  } catch (e) {
    if (e.name === 'AbortError') return
    error = true
  }
  update()
}

app.addEventListener('input', (event) => {
  if (event.target.id !== 'q') return
  query = event.target.value
  clearTimeout(timer)
  timer = setTimeout(run, 150)
})
app.addEventListener('click', (event) => {
  const chip = event.target.closest('[data-q]')
  if (chip) {
    query = chip.dataset.q
    document.querySelector('#q').value = query
    return run()
  }
  if (event.target.id === 'lang') {
    lang = lang === 'vi' ? 'en' : 'vi'
    const url = new URL(location.href)
    url.searchParams.set('lang', lang)
    history.replaceState(null, '', url)
    render()
    document.querySelector('#lang').focus()
  }
})

shop = await (await fetch('/api/shop')).json()
render()
if (query) run()
