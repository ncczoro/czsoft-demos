/** Turns a QR code into an RGBA image, so tests can scan it with jsQR the way a phone camera would. */
import { encode } from 'uqr'

export interface Image {
  data: Uint8ClampedArray
  width: number
  height: number
}

export function qrImage(text: string, moduleSize = 4, border = 4): Image {
  const { data: modules, size } = encode(text, { ecc: 'M', border: 0 })
  const width = (size + border * 2) * moduleSize
  const data = new Uint8ClampedArray(width * width * 4).fill(255)
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      if (!modules[y][x]) continue
      for (let dy = 0; dy < moduleSize; dy++) {
        for (let dx = 0; dx < moduleSize; dx++) {
          const offset = (((y + border) * moduleSize + dy) * width + (x + border) * moduleSize + dx) * 4
          data[offset] = data[offset + 1] = data[offset + 2] = 0
        }
      }
    }
  }
  return { data, width, height: width }
}
