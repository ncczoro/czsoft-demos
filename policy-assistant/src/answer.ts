/** Retrieval-augmented answers: find the closest handbook sections, then ask the model to answer only from them. */
import type { Message } from './ollama.ts'
import type { SearchIndex } from './store.ts'
import { topK } from './vector.ts'

export const SYSTEM_PROMPT = `Bạn là trợ lý nội bộ của công ty, trả lời câu hỏi của nhân viên về quy định trong sổ tay.
Quy tắc:
1. Chỉ dùng thông tin trong các đoạn tài liệu được đánh số. Không dùng kiến thức bên ngoài, không suy đoán.
2. Áp dụng quy định vào đúng trường hợp trong câu hỏi. So sánh số tiền với các mức trong quy định (1 triệu = 1.000.000 đồng). Nếu quy định có một nhóm chung như "các trường hợp khác" hoặc "nơi khác", áp dụng nhóm đó cho trường hợp không được nêu tên.
3. Nêu câu trả lời trước, rồi lý do ngắn gọn. Tối đa 3 câu.
4. Ghi nguồn ngay sau mỗi ý bằng số của đoạn tài liệu trong ngoặc vuông, ví dụ [2].
5. Chỉ khi không đoạn tài liệu nào liên quan đến câu hỏi, viết đúng một câu: "Tài liệu không đề cập." (tiếng Anh: "The documents do not mention this."). Không bao giờ vừa trả lời vừa viết câu này.`

const VIETNAMESE = /[àáạảãâầấậẩẫăằắặẳẵèéẹẻẽêềếệểễìíịỉĩòóọỏõôồốộổỗơờớợởỡùúụủũưừứựửữỳýỵỷỹđ]/i

/** The question's language, from its letters: Vietnamese if it has Vietnamese diacritics. */
export function languageOf(question: string): 'vi' | 'en' {
  return VIETNAMESE.test(question) ? 'vi' : 'en'
}

export interface Source {
  n: number
  doc: string
  title: string
  heading: string
  text: string
  score: number
}

export interface Answer {
  question: string
  answer: string
  /** Sources the answer cites, in the order of their numbers. */
  citations: Source[]
  /** Everything retrieved and shown to the model. */
  retrieved: Source[]
  refused: boolean
  ms: number
}

export interface AskDeps {
  index: SearchIndex
  embed: (texts: string[]) => Promise<number[][]>
  chat: (messages: Message[]) => Promise<string>
  k?: number
}

export function buildMessages(question: string, sources: Source[]): Message[] {
  const context = sources.map((s) => `[${s.n}] ${s.title} – ${s.heading}: ${s.text}`).join('\n\n')
  return [
    { role: 'system', content: SYSTEM_PROMPT },
    {
      role: 'user',
      content: `Tài liệu:\n${context}\n\nCâu hỏi: ${question}\n\n${languageOf(question) === 'vi' ? 'Trả lời bằng tiếng Việt.' : 'Answer in English.'}`,
    },
  ]
}

/** Small models sometimes cite "(1)" instead of "[1]". Rewrite those to brackets when the number is a real source. */
export function normaliseCitations(answer: string, sourceCount: number): string {
  return answer.replace(/\((\d{1,2})\)/g, (match, n: string) => (Number(n) >= 1 && Number(n) <= sourceCount ? `[${n}]` : match))
}

/** Source numbers cited in an answer, e.g. "… [1] … [3][1]" → [1, 3]. */
export function citedNumbers(answer: string): number[] {
  const numbers = [...answer.matchAll(/\[(\d+(?:\s*,\s*\d+)*)\]/g)].flatMap((m) => m[1].split(',').map((n) => Number(n.trim())))
  return [...new Set(numbers)].sort((a, b) => a - b)
}

/** A refusal is an answer that is only the refusal sentence, not an answer that mentions it in passing. */
export function isRefusal(answer: string): boolean {
  return /^(tài liệu không đề cập|the documents do not mention)[^.]*\.?$/i.test(answer.trim())
}

export async function ask(question: string, deps: AskDeps): Promise<Answer> {
  const started = performance.now()
  const [queryVector] = await deps.embed([question])
  const retrieved = topK(queryVector, deps.index.chunks, deps.k ?? 4).map(({ vector: _, id: __, ...chunk }, i) => ({
    ...chunk,
    n: i + 1,
  }))
  const answer = normaliseCitations(await deps.chat(buildMessages(question, retrieved)), retrieved.length)
  const refused = isRefusal(answer)
  const cited = new Set(citedNumbers(answer))
  return {
    question,
    answer,
    citations: refused ? [] : retrieved.filter((source) => cited.has(source.n)),
    retrieved,
    refused,
    ms: Math.round(performance.now() - started),
  }
}
