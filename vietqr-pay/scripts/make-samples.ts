/** Writes the four sample QR images the checker offers. Run: npm run samples */
import { mkdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { renderSVG } from 'uqr'
import { samplePayloads } from '../src/shop.ts'

const dir = join(import.meta.dirname, '..', 'public', 'samples')
mkdirSync(dir, { recursive: true })
for (const [name, payload] of Object.entries(samplePayloads())) {
  writeFileSync(join(dir, `${name}.svg`), renderSVG(payload, { ecc: 'M', border: 4, pixelSize: 10 }))
  console.log(`${name}.svg  ${payload}`)
}
