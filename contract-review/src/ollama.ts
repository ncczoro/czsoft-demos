/** A minimal client for a local Ollama server with structured output. Nothing leaves the machine. */
import type { Generate } from './review.ts'

export interface ModelConfig {
  host: string
  chatModel: string
}

function normaliseHost(host: string): string {
  return (host.startsWith('http') ? host : `http://${host}`).replace(/\/$/, '')
}

export const MODELS: ModelConfig = {
  host: normaliseHost(process.env.OLLAMA_HOST ?? '127.0.0.1:11434'),
  chatModel: process.env.CHAT_MODEL ?? 'qwen3:4b-instruct',
}

export function ollamaGenerate(config: ModelConfig = MODELS): Generate {
  return async (system, user, schema) => {
    let response: Response
    try {
      response = await fetch(`${config.host}/api/chat`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({
          model: config.chatModel,
          messages: [
            { role: 'system', content: system },
            { role: 'user', content: user },
          ],
          format: schema,
          stream: false,
          options: { temperature: 0, num_ctx: 8192 },
        }),
      })
    } catch {
      throw new Error(`Cannot reach Ollama at ${config.host}. Start it with "ollama serve".`)
    }
    if (!response.ok) throw new Error(`Ollama chat failed: ${response.status} ${await response.text()}`)
    return ((await response.json()) as { message: { content: string } }).message.content
  }
}
