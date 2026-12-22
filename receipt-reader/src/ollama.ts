/** A minimal client for a local Ollama server with a vision model and structured output. Nothing leaves the machine. */
import type { Generate } from './receipt.ts'

export interface ModelConfig {
  host: string
  visionModel: string
}

function normaliseHost(host: string): string {
  return (host.startsWith('http') ? host : `http://${host}`).replace(/\/$/, '')
}

export const MODELS: ModelConfig = {
  host: normaliseHost(process.env.OLLAMA_HOST ?? '127.0.0.1:11434'),
  visionModel: process.env.VISION_MODEL ?? 'qwen3-vl:4b-instruct',
}

export function ollamaGenerate(config: ModelConfig = MODELS): Generate {
  return async (system, user, image, schema) => {
    let response: Response
    try {
      response = await fetch(`${config.host}/api/chat`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({
          model: config.visionModel,
          messages: [
            { role: 'system', content: system },
            { role: 'user', content: user, images: [image] },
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
