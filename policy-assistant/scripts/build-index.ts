/** Chunks the handbook and embeds every section with the local embedding model. Run: npm run index */
import { join } from 'node:path'
import { embed, MODELS } from '../src/ollama.ts'
import { buildIndex, readHandbook, saveIndex } from '../src/store.ts'

const root = join(import.meta.dirname, '..')
const chunks = readHandbook(join(root, 'handbook'))
const started = performance.now()
const index = await buildIndex(chunks, (texts) => embed(texts), MODELS.embedModel)
saveIndex(join(root, 'data', 'index.json'), index)
console.log(`Indexed ${chunks.length} sections with ${MODELS.embedModel} in ${Math.round(performance.now() - started)} ms`)
