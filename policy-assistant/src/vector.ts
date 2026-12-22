/** Cosine similarity and top-k search over an in-memory list. Enough for a few thousand chunks. */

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

export function topK<T extends { vector: number[] }>(query: number[], items: T[], k: number): (T & { score: number })[] {
  return items
    .map((item) => ({ ...item, score: cosine(query, item.vector) }))
    .sort((a, b) => b.score - a.score)
    .slice(0, k)
}
