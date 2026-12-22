/** A minimal client for a local Ollama server with tool calling. Nothing leaves the machine. */

export interface ToolCall {
  function: { name: string; arguments: unknown }
}

export interface Message {
  role: 'system' | 'user' | 'assistant' | 'tool'
  content: string
  tool_calls?: ToolCall[]
  tool_name?: string
}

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

export type Chat = (messages: Message[], tools: readonly unknown[]) => Promise<Message>

export function ollamaChat(config: ModelConfig = MODELS): Chat {
  return async (messages, tools) => {
    let response: Response
    try {
      response = await fetch(`${config.host}/api/chat`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ model: config.chatModel, messages, tools, stream: false, options: { temperature: 0 } }),
      })
    } catch {
      throw new Error(`Cannot reach Ollama at ${config.host}. Start it with "ollama serve".`)
    }
    if (!response.ok) throw new Error(`Ollama chat failed: ${response.status} ${await response.text()}`)
    const { message } = (await response.json()) as { message: Message }
    return { role: 'assistant', content: (message.content ?? '').trim(), ...(message.tool_calls?.length ? { tool_calls: message.tool_calls } : {}) }
  }
}
