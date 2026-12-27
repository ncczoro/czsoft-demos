import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { ask, levelOf } from './rules.ts'
import { fact } from '../../shared/fact.ts'

/** Works the question out from its text alone, the way a player would. */
function solve(text: string): number {
  const missing = text.match(/^(\d+) \+ \? = (\d+)$/)
  if (missing) return Number(missing[2]) - Number(missing[1])
  const parts = text.split(' ')
  let sum = Number(parts[0])
  for (let i = 1; i < parts.length; i += 2) {
    const n = Number(parts[i + 1])
    sum = { '+': sum + n, '−': sum - n, '×': sum * n, '÷': sum / n }[parts[i]!]!
  }
  return sum
}

test('20,000 questions: the answer is right, whole, and there exactly once among four', () => {
  const rng = new Rng(1)
  for (let i = 0; i < 20_000; i++) {
    const q = ask(i % 40, i % 3, rng)
    assert.equal(solve(q.text), q.answer, q.text)
    assert.ok(Number.isInteger(q.answer) && q.answer >= 0, q.text)
    assert.equal(new Set(q.choices).size, 4, `${q.text}: ${q.choices}`)
    assert.equal(q.choices[q.at], q.answer)
    assert.ok(q.choices.every((n) => n >= 0))
  }
  fact('20,000 questions worked out again from their text; every answer right and offered once')
})

test('numbers grow with the player, and the same question never comes twice in a row', () => {
  const rng = new Rng(2)
  const mean = (right: number) => Array.from({ length: 500 }, () => ask(right, 0, rng).answer).reduce((a, b) => a + b, 0) / 500
  assert.ok(mean(0) < 25 && mean(27) > 60, `${mean(0)} ${mean(27)}`)
  assert.equal(levelOf(0), 1)
  assert.equal(levelOf(99), 10)
  let last = ''
  for (let i = 0; i < 2000; i++) {
    const q = ask(0, 1, rng, last)
    assert.notEqual(q.text, last)
    last = q.text
  }
})
