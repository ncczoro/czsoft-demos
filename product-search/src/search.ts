/** Runs one query three ways, so the page and the evaluation can compare them side by side. */
import { CATEGORIES, type Category, type Product } from './catalog.ts'
import { fuse } from './fuse.ts'
import { keywordIndex } from './keyword.ts'
import { plainSearch } from './plain.ts'
import { nearest, type Vectors } from './semantic.ts'
import { lower } from './text.ts'

export type Method = 'plain' | 'keyword' | 'semantic'

export interface Hit {
  id: string
  name: string
  category: Category
  categoryName: { vi: string; en: string }
  price: number
  via: Method[]
}

export interface Block {
  ms: number
  hits: Hit[]
}

export interface Results {
  query: string
  plain: Block
  keyword: Block
  hybrid: Block & { semantic: boolean; reason?: string }
}

export interface Deps {
  products: Product[]
  vectors: Vectors | null
  embed: (texts: string[]) => Promise<number[][]>
}

const CACHE_SIZE = 500

export function createSearch(deps: Deps, { k = 5, depth = 20 } = {}): (query: string) => Promise<Results> {
  const keyword = keywordIndex(deps.products)
  const byId = new Map(deps.products.map((p) => [p.id, p]))
  const cache = new Map<string, number[]>()

  const hit = (id: string, via: Method[]): Hit => {
    const p = byId.get(id)!
    return { id, name: p.name, category: p.category, categoryName: CATEGORIES[p.category], price: p.price, via }
  }

  async function queryVector(query: string): Promise<number[]> {
    const key = lower(query.trim())
    const cached = cache.get(key)
    if (cached) return cached
    const [vector] = await deps.embed([query])
    if (cache.size >= CACHE_SIZE) cache.delete(cache.keys().next().value!)
    cache.set(key, vector)
    return vector
  }

  return async (query) => {
    let start = performance.now()
    const plain = plainSearch(deps.products, query, k)
    const plainMs = performance.now() - start

    start = performance.now()
    const kw = keyword(query, depth).map((r) => r.id)
    const keywordMs = performance.now() - start

    start = performance.now()
    let semantic: string[] = []
    let reason: string | undefined
    if (!deps.vectors) reason = 'The meaning index is not built. Run "npm run index".'
    else {
      try {
        semantic = nearest(deps.vectors, await queryVector(query), depth).map((r) => r.id)
      } catch (error) {
        reason = error instanceof Error ? error.message : String(error)
      }
    }
    const fused = fuse({ keyword: kw, semantic }).slice(0, k)
    const hybridMs = keywordMs + performance.now() - start

    return {
      query,
      plain: { ms: plainMs, hits: plain.map((id) => hit(id, ['plain'])) },
      keyword: { ms: keywordMs, hits: kw.slice(0, k).map((id) => hit(id, ['keyword'])) },
      hybrid: {
        ms: hybridMs,
        hits: fused.map((r) => hit(r.id, r.via as Method[])),
        semantic: !reason,
        ...(reason ? { reason } : {}),
      },
    }
  }
}
