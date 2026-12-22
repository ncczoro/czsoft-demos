/**
 * Parses and checks the sample invoices many times in Node (with @xmldom/xmldom) and prints the time per invoice.
 * Browsers use their native DOMParser, which is usually faster. Run: npm run bench
 */
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { DOMParser } from '@xmldom/xmldom'
import { checkInvoice } from '../src/check.ts'
import { readInvoice } from '../src/invoice.ts'

const dir = join(import.meta.dirname, '..', 'public', 'samples')
const files: string[] = JSON.parse(readFileSync(join(dir, 'index.json'), 'utf8'))
const xml = files.map((file) => readFileSync(join(dir, file), 'utf8'))
const ROUNDS = 1000
const parser = new DOMParser()

const run = () => {
  for (const text of xml) checkInvoice(readInvoice(parser.parseFromString(text, 'text/xml') as unknown as Document, 'x'))
}
for (let i = 0; i < 50; i++) run() // warm up
const start = performance.now()
for (let i = 0; i < ROUNDS; i++) run()
const ms = performance.now() - start
const count = ROUNDS * xml.length
console.log(`${count} invoices in ${ms.toFixed(0)} ms: ${((ms / count) * 1000).toFixed(0)} µs each, ${Math.round(count / (ms / 1000))} per second (Node ${process.version}, ${process.arch})`)
