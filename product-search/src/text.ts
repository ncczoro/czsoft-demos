/** Vietnamese text helpers: compare words with or without accents. */

/** Lower case, in the composed Unicode form, so text pasted from macOS (decomposed) matches text typed on Windows. */
export function lower(text: string): string {
  return text.normalize('NFC').toLowerCase()
}

/** Drops accents and tone marks: "Nồi chiên không dầu" → "noi chien khong dau". Also turns đ into d. */
export function fold(text: string): string {
  return text
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .replace(/đ/g, 'd')
    .replace(/Đ/g, 'D')
    .toLowerCase()
}

/** Splits text into words on anything that is not a letter or a digit. */
export function words(text: string): string[] {
  return lower(text)
    .split(/[^\p{L}\p{N}]+/u)
    .filter(Boolean)
}

/** Has at least one accent or tone mark, so the customer typed it on purpose. */
export function hasMarks(word: string): boolean {
  return fold(word) !== lower(word)
}
