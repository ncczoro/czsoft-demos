import assert from 'node:assert/strict'
import test from 'node:test'
import { Rng } from '../../engine/rng.ts'
import { accuracy, over, press, start, step, WINDOWS, type State } from './rules.ts'
import { read, SONGS } from './songs.ts'
import { fact } from '../../shared/fact.ts'

function play(s: State, fingers: (s: State) => number[]): State {
  while (!over(s)) {
    for (const lane of fingers(s)) press(s, lane)
    step(s, 1 / 60)
  }
  return s
}

test('tune and bass of every song fill whole bars and end together', () => {
  for (const song of SONGS) {
    const [tune, bass] = [song.tune, song.bass].map((v) => read(v).reduce((a, n) => a + n.beats, 0)) as [number, number]
    assert.equal(tune, bass, song.en)
    assert.equal(tune % song.bar, 0, song.en)
  }
})

test('playing on the beat gets everything; tapping at random gets little', () => {
  for (let level = 1; level <= SONGS.length * 4; level++) {
    const best = play(start(level), (s) => s.notes.filter((n) => n.mark === null && Math.abs(n.time - s.time) <= 1 / 60).map((n) => n.lane))
    assert.equal(accuracy(best), 1, `${best.song.en}: ${best.counts}`)
    assert.equal(best.longest, best.notes.length)
    const rng = new Rng(level)
    const wild = play(start(level), () => (rng.chance(6 / 60) ? [rng.int(4)] : []))
    assert.ok(accuracy(wild) < 0.45, `${accuracy(wild)}`)
  }
})

test('two thumbs can keep up: never more than six notes in a second, songs last 20 to 40 seconds', () => {
  const lines: string[] = []
  for (let level = 1; level <= SONGS.length; level++) {
    const { notes, song, length } = start(level)
    let most = 0
    for (const n of notes) most = Math.max(most, notes.filter((m) => m.time >= n.time && m.time < n.time + 1).length)
    const lanes = [0, 1, 2, 3].map((l) => notes.filter((n) => n.lane === l).length)
    lines.push(`${song.en} ${notes.length} notes in ${length.toFixed(0)} s, at most ${most} a second`)
    assert.ok(most <= 6, `${song.en}: ${most}`)
    assert.ok(length > 20 && length < 42, `${song.en}: ${length}`)
    assert.ok(Math.min(...lanes) >= notes.length * 0.1, `${song.en}: ${lanes}`)
    notes.forEach((n, i) => i && n.lane === notes[i - 1]!.lane && assert.equal(n.midi, notes[i - 1]!.midi))
  }
  fact(lines.join('; '))
})

test('the nearer to the beat, the better the mark', () => {
  const at = (off: number) => {
    const s = start(1)
    s.time = s.notes[0]!.time + off
    return press(s, s.notes[0]!.lane)?.mark ?? null
  }
  assert.deepEqual([0, 0.04, -0.08, 0.14, 0.2].map(at), [0, 0, 1, 2, null])
  assert.ok(WINDOWS[0] < WINDOWS[1] && WINDOWS[1] < WINDOWS[2])
})
