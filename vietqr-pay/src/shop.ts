/** The invented shop and order the demo uses. Account numbers are deliberately fake: do not transfer money. */
import { QRPay } from 'vietnam-qr-pay'
import { makePayment, type Account } from './payment.ts'

export const SHOP = {
  name: 'CỬA HÀNG MẪU C (DỮ LIỆU MẪU)',
  account: { bankBin: '970436', number: '0000000000' } satisfies Account,
}

export const ORDER = {
  code: 'DH000123',
  items: [
    { name: { vi: 'Bình giữ nhiệt 500 ml', en: 'Insulated bottle, 500 ml' }, quantity: 2, price: 225_000 },
    { name: { vi: 'Túi vải canvas', en: 'Canvas tote bag' }, quantity: 1, price: 800_000 },
  ],
  get amount(): number {
    return this.items.reduce((sum, item) => sum + item.quantity * item.price, 0)
  },
}

export const ORDER_NOTE = `${ORDER.code} Thanh toán đơn hàng`

/** Four codes a shop might meet: its own, one pasted over it, one edited by hand, one without an amount. */
export function samplePayloads(): Record<'shop' | 'sticker' | 'edited' | 'static', string> {
  const shop = makePayment(SHOP.account, ORDER.amount, ORDER_NOTE)
  return {
    shop,
    sticker: makePayment({ bankBin: '970418', number: '9999999999' }, ORDER.amount, ORDER_NOTE),
    edited: shop.replace(`54${String(ORDER.amount).length.toString().padStart(2, '0')}${ORDER.amount}`, '54071050000'),
    static: QRPay.initVietQR({ bankBin: SHOP.account.bankBin, bankNumber: SHOP.account.number }).build(),
  }
}
