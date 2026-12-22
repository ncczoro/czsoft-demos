/**
 * The baseline: the product name contains the query, ignoring case. This is what a shop gets from
 * `name LIKE '%query%'` in SQLite or PostgreSQL, or `name.includes(query)` in JavaScript.
 */
import type { Product } from './catalog.ts'
import { lower } from './text.ts'

export function plainSearch(products: Product[], query: string, k: number): string[] {
  const q = lower(query.trim())
  if (!q) return []
  return products
    .filter((p) => lower(p.name).includes(q))
    .slice(0, k)
    .map((p) => p.id)
}
