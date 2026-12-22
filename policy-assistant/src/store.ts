/** Builds, saves and loads the search index: every handbook chunk with its embedding. */
import { readdirSync, readFileSync, mkdirSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { chunkMarkdown, embeddingText, type Chunk } from './chunk.ts'

export interface IndexedChunk extends Chunk {
  vector: number[]
}

export interface SearchIndex {
  embedModel: string
  createdAt: string
  chunks: IndexedChunk[]
}

export function readHandbook(dir: string): Chunk[] {
  return readdirSync(dir)
    .filter((file) => file.endsWith('.md'))
    .sort()
    .flatMap((file) => chunkMarkdown(file, readFileSync(join(dir, file), 'utf8')))
}

export async function buildIndex(
  chunks: Chunk[],
  embed: (texts: string[]) => Promise<number[][]>,
  embedModel: string,
): Promise<SearchIndex> {
  const vectors = await embed(chunks.map(embeddingText))
  return {
    embedModel,
    createdAt: new Date().toISOString(),
    chunks: chunks.map((chunk, i) => ({ ...chunk, vector: vectors[i] })),
  }
}

export function saveIndex(path: string, index: SearchIndex): void {
  mkdirSync(dirname(path), { recursive: true })
  writeFileSync(path, JSON.stringify(index))
}

/** Loads the index, refusing one built with a different embedding model: its vectors would not compare. */
export function loadIndex(path: string, embedModel: string): SearchIndex {
  let index: SearchIndex
  try {
    index = JSON.parse(readFileSync(path, 'utf8')) as SearchIndex
  } catch {
    throw new Error(`No index at ${path}. Run "npm run index" first.`)
  }
  if (index.embedModel !== embedModel) {
    throw new Error(`The index was built with ${index.embedModel}, not ${embedModel}. Run "npm run index" again.`)
  }
  return index
}
