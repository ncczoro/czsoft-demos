/**
 * Meaning-based search: products and the query become bge-m3 vectors; the closest products win.
 * Each product has two vectors, its text as written and the same text without accents, because the model
 * places "may hut bui" far from "máy hút bụi". A product scores the better of the two.
 */
import { existsSync, readFileSync, writeFileSync } from 'node:fs'

export interface Vectors {
  model: string
  items: { id: string; vector: number[]; folded: number[] }[]
}

export function saveVectors(path: string, vectors: Vectors): void {
  writeFileSync(path, JSON.stringify(vectors))
}

/** Returns null when the index has not been built, so search can still run on keywords alone. */
export function loadVectors(path: string, model: string): Vectors | null {
  if (!existsSync(path)) return null
  const vectors = JSON.parse(readFileSync(path, 'utf8')) as Vectors
  if (vectors.model !== model || !vectors.items[0]?.folded) {
    throw new Error(`The index is out of date or was built with another model than ${model}. Run "npm run index" again.`)
  }
  return vectors
}

export function cosine(a: number[], b: number[]): number {
  let dot = 0
  let na = 0
  let nb = 0
  for (let i = 0; i < a.length; i++) {
    dot += a[i] * b[i]
    na += a[i] * a[i]
    nb += b[i] * b[i]
  }
  return na && nb ? dot / Math.sqrt(na * nb) : 0
}

export function nearest(vectors: Vectors, query: number[], k: number): { id: string; score: number }[] {
  return vectors.items
    .map((item) => ({ id: item.id, score: Math.max(cosine(query, item.vector), cosine(query, item.folded)) }))
    .sort((a, b) => b.score - a.score)
    .slice(0, k)
}
