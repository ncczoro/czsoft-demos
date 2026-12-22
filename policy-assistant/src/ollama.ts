/** A minimal client for a local Ollama server. Nothing leaves the machine. */

export interface Message {
  role: 'system' | 'user' | 'assistant'
  content: string
}

export interface ModelConfig {
  host: string
  chatModel: string
  embedModel: string
}

function normaliseHost(host: string): string {
  return (host.startsWith('http') ? host : `http://${host}`).replace(/\/$/, '')
}

export const MODELS: ModelConfig = {
  host: normaliseHost(process.env.OLLAMA_HOST ?? '127.0.0.1:11434'),
  chatModel: process.env.CHAT_MODEL ?? 'qwen3:4b-instruct',
  embedModel: process.env.EMBED_MODEL ?? 'bge-m3',
}

async function post<T>(path: string, body: unknown, config: ModelConfig): Promise<T> {
  let response: Response
  try {
    response = await fetch(`${config.host}${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(body),
    })
  } catch {
    throw new Error(`Cannot reach Ollama at ${config.host}. Start it with "ollama serve".`)
  }
  if (!response.ok) throw new Error(`Ollama ${path} failed: ${response.status} ${await response.text()}`)
  return (await response.json()) as T
}

export async function embed(texts: string[], config: ModelConfig = MODELS): Promise<number[][]> {
  const result = await post<{ embeddings: number[][] }>('/api/embed', { model: config.embedModel, input: texts }, config)
  return result.embeddings
}

export async function chat(messages: Message[], config: ModelConfig = MODELS): Promise<string> {
  const result = await post<{ message: { content: string } }>(
    '/api/chat',
    { model: config.chatModel, messages, stream: false, options: { temperature: 0 } },
    config,
  )
  return result.message.content.trim()
}
