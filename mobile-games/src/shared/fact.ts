/** For tests: prints a number they found, in a form `npm run measure` collects. */
export const fact = (text: string): void => console.log(`fact: ${text}`)
/** "3 to 27" for a list of numbers. */
export const span = (list: readonly number[]): string => {
  const [a, b] = [Math.min(...list), Math.max(...list)]
  return a === b ? String(a) : `${a} to ${b}`
}
