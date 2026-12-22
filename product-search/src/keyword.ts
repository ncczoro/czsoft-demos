/**
 * Keyword search with MiniSearch (BM25). Every word is indexed twice, as typed and without accents, so
 * "noi chien" finds "Nồi chiên" and a query typed with the right accents still ranks exact words higher.
 * Prefix and fuzzy matching handle unfinished words and small typos.
 */
import MiniSearch from 'minisearch'
import { CATEGORIES, type Product } from './catalog.ts'
import { fold, lower, words } from './text.ts'

/** Both forms of a word: as typed (lower case) and without accents. */
export function forms(word: string): string[] {
  const typed = lower(word)
  const plain = fold(word)
  return typed === plain ? [plain] : [typed, plain]
}

interface Doc {
  id: string
  name: string
  category: string
  desc: string
}

export type KeywordSearch = (query: string, k: number) => { id: string; score: number }[]

export function keywordIndex(products: Product[]): KeywordSearch {
  const index = new MiniSearch<Doc>({
    fields: ['name', 'category', 'desc'],
    tokenize: words,
    processTerm: forms,
    searchOptions: {
      boost: { name: 3, category: 1.5, desc: 1 },
      prefix: (term) => term.length >= 3,
      fuzzy: (term) => (term.length >= 4 ? 0.25 : false),
      combineWith: 'OR',
    },
  })
  index.addAll(products.map((p) => ({ id: p.id, name: p.name, category: CATEGORIES[p.category].vi, desc: p.desc })))
  return (query, k) =>
    index
      .search(query)
      .slice(0, k)
      .map((r) => ({ id: String(r.id), score: r.score }))
}
