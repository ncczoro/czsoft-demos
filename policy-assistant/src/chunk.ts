/** Splits a handbook page into one chunk per "##" section, keeping the page title for context. */

export interface Chunk {
  /** "02-nghi-phep#0" */
  id: string
  /** File name without .md, e.g. "02-nghi-phep". */
  doc: string
  /** The page's "#" title. */
  title: string
  /** The section's "##" heading. */
  heading: string
  text: string
}

export function chunkMarkdown(file: string, markdown: string): Chunk[] {
  const doc = file.replace(/\.md$/, '')
  const lines = markdown.replace(/<!--[\s\S]*?-->/g, '').split('\n')
  const title = lines.find((line) => line.startsWith('# '))?.slice(2).trim() ?? doc
  const chunks: Chunk[] = []
  let heading = ''
  let body: string[] = []
  const flush = () => {
    const text = body.join(' ').replace(/\s+/g, ' ').trim()
    if (heading && text) chunks.push({ id: `${doc}#${chunks.length}`, doc, title, heading, text })
    body = []
  }
  for (const line of lines) {
    if (line.startsWith('## ')) {
      flush()
      heading = line.slice(3).trim()
    } else if (!line.startsWith('# ')) {
      body.push(line)
    }
  }
  flush()
  return chunks
}

/** The text that gets embedded: page title and heading give a short section its context. */
export function embeddingText(chunk: Chunk): string {
  return `${chunk.title} – ${chunk.heading}: ${chunk.text}`
}
