/** Embeds every product, with and without accents, using the local model. Writes data/vectors.json. Run: npm run index */
import { mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { PRODUCTS, productText } from '../src/catalog.ts'
import { embed, MODELS } from '../src/ollama.ts'
import { saveVectors, type Vectors } from '../src/semantic.ts'
import { fold } from '../src/text.ts'

const root = join(import.meta.dirname, '..')
const start = performance.now()
const items: Vectors['items'] = []
for (let i = 0; i < PRODUCTS.length; i += 32) {
  const batch = PRODUCTS.slice(i, i + 32)
  const vectors = await embed(batch.map(productText))
  const folded = await embed(batch.map((p) => fold(productText(p))))
  batch.forEach((p, j) => items.push({ id: p.id, vector: vectors[j], folded: folded[j] }))
}
mkdirSync(join(root, 'data'), { recursive: true })
saveVectors(join(root, 'data', 'vectors.json'), { model: MODELS.embedModel, items })
console.log(`Embedded ${items.length} products with ${MODELS.embedModel} in ${((performance.now() - start) / 1000).toFixed(1)} s`)
