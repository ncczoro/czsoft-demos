/** Vietnamese words for an amount in VND, as written on invoices: 1080000 → "Một triệu không trăm tám mươi nghìn đồng". */
const DIGITS = ['không', 'một', 'hai', 'ba', 'bốn', 'năm', 'sáu', 'bảy', 'tám', 'chín']
const SCALES = ['', 'nghìn', 'triệu', 'tỷ']

function triple(n: number, full: boolean): string {
  const h = Math.floor(n / 100)
  const t = Math.floor((n % 100) / 10)
  const u = n % 10
  const words: string[] = []
  if (full || h > 0) words.push(DIGITS[h], 'trăm')
  if (t === 0) {
    if (u > 0) words.push(...(full || h > 0 ? ['linh', DIGITS[u]] : [DIGITS[u]]))
  } else if (t === 1) {
    words.push('mười')
    if (u === 5) words.push('lăm')
    else if (u > 0) words.push(DIGITS[u])
  } else {
    words.push(DIGITS[t], 'mươi')
    if (u === 1) words.push('mốt')
    else if (u === 4) words.push('tư')
    else if (u === 5) words.push('lăm')
    else if (u > 0) words.push(DIGITS[u])
  }
  return words.join(' ')
}

export function inWords(amount: number): string {
  if (!Number.isInteger(amount) || amount < 0 || amount >= 1e12) throw new RangeError(`Unsupported amount: ${amount}`)
  if (amount === 0) return 'Không đồng'
  const groups: number[] = []
  for (let rest = amount; rest > 0; rest = Math.floor(rest / 1000)) groups.push(rest % 1000)
  const parts: string[] = []
  let started = false
  for (let i = groups.length - 1; i >= 0; i--) {
    if (groups[i] === 0) continue
    parts.push(triple(groups[i], started), SCALES[i])
    started = true
  }
  const text = parts.filter(Boolean).join(' ')
  return text[0].toUpperCase() + text.slice(1) + ' đồng'
}
