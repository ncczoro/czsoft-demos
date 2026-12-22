/**
 * Reciprocal rank fusion: each list gives a product 1 / (k + rank). Scores from different methods are not
 * comparable (BM25 against cosine), but ranks are, so no weights need tuning. k = 60 is the usual value.
 */
export function fuse(lists: Record<string, string[]>, k = 60): { id: string; score: number; via: string[] }[] {
  const scores = new Map<string, { score: number; via: string[] }>()
  for (const [name, ids] of Object.entries(lists)) {
    ids.forEach((id, rank) => {
      const entry = scores.get(id) ?? { score: 0, via: [] }
      entry.score += 1 / (k + rank + 1)
      entry.via.push(name)
      scores.set(id, entry)
    })
  }
  return [...scores.entries()].map(([id, entry]) => ({ id, ...entry })).sort((a, b) => b.score - a.score)
}
