/**
 * Makes 1,000 random orders (every bank, amounts up to 13 digits, Vietnamese notes), draws each code, scans the
 * image with jsQR and checks it. Prints how many came back intact and the time per code. Run: npm run bench
 */
import jsQR from 'jsqr'
import { BANKS, checkPayment, makePayment } from '../src/payment.ts'
import { qrImage } from '../src/pixels.ts'

const WORDS = ['Thanh toán', 'đơn hàng', 'Giao nhanh', 'Quà tặng', 'Đặt cọc', 'Phí vận chuyển', 'Hoá đơn', 'tháng 12']
let seed = 20261223
const random = () => ((seed = (seed * 1103515245 + 12345) % 2 ** 31) / 2 ** 31)
const pick = <T>(list: T[]) => list[Math.floor(random() * list.length)]

const runs = 1000
let intact = 0
const started = performance.now()
for (let i = 0; i < runs; i++) {
  const account = { bankBin: pick(BANKS).bin, number: String(Math.floor(random() * 1e12)).padStart(12, '0') }
  const amount = 1 + Math.floor(random() * 10 ** (1 + Math.floor(random() * 12)))
  const orderCode = `DH${String(i).padStart(6, '0')}`
  const payload = makePayment(account, amount, `${orderCode} ${pick(WORDS)} ${pick(WORDS)}`)
  const image = qrImage(payload)
  const scanned = jsQR(image.data, image.width, image.height)?.data
  if (scanned === payload && checkPayment(scanned, { account, amount, orderCode }).findings.length === 0) intact++
}
const ms = performance.now() - started
console.log(`${intact} of ${runs} codes scanned back intact and passed the check; ${(ms / runs).toFixed(1)} ms per code (make, draw, scan, check)`)
