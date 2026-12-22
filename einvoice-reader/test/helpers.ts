import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { DOMParser } from '@xmldom/xmldom'
import { readInvoice, type Invoice } from '../src/invoice.ts'

export const SAMPLES_DIR = join(import.meta.dirname, '..', 'public', 'samples')

export function parseXml(xml: string, file = 'test.xml'): Invoice {
  const doc = new DOMParser().parseFromString(xml, 'text/xml') as unknown as Document
  return readInvoice(doc, file)
}

export function sample(file: string): Invoice {
  return parseXml(readFileSync(join(SAMPLES_DIR, file), 'utf8'), file)
}
