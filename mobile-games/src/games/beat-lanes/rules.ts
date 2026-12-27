import { read, SONGS, type Song } from './songs.ts'

/** Seconds a note is visible before it reaches the line. */
export const FALL = 1.75
/** Seconds off the beat for Perfect, Great and OK. */
export const WINDOWS = [0.05, 0.095, 0.15] as const
const POINTS = [100, 70, 40] as const
const WORTH = [1, 0.75, 0.4] as const

export interface Note {
  time: number
  long: number
  midi: number
  lane: number
  /** null while it can still be hit; 0 to 2 for Perfect, Great, OK; 3 for a miss. */
  mark: number | null
}
export interface State {
  song: Song
  time: number
  notes: Note[]
  bass: { time: number; long: number; midi: number }[]
  played: number
  score: number
  combo: number
  longest: number
  counts: [perfect: number, great: number, ok: number, missed: number]
  length: number
}

export const songOf = (level: number): Song => SONGS[(level - 1) % SONGS.length]!
/** Every fifth level brings the same songs back, a little faster. */
export const speedOf = (level: number): number => Math.min(1.45, 1 + Math.floor((level - 1) / SONGS.length) * 0.12)

export function start(level: number): State {
  const song = songOf(level)
  const beat = 60 / (song.tempo * speedOf(level))
  const tune = read(song.tune)
  // Low notes to the left, high ones to the right, each lane about as busy as the others.
  const sorted = tune.map((n) => n.midi).sort((a, b) => a - b)
  const cuts = [0.25, 0.5, 0.75].map((k) => sorted[Math.floor(sorted.length * k)]!)
  const notes: Note[] = []
  for (const n of tune) {
    let lane = cuts.filter((c) => n.midi >= c).length
    const last = notes.at(-1)
    // Two different notes in one lane look like one note repeated: step aside, the way the tune goes.
    if (last && last.lane === lane && last.midi !== n.midi) lane = n.midi > last.midi ? (lane < 3 ? lane + 1 : 2) : lane > 0 ? lane - 1 : 1
    notes.push({ time: n.at * beat, long: n.beats * beat, midi: n.midi, lane, mark: null })
  }
  const end = notes.at(-1)!
  return { song, time: -2.4, notes, bass: read(song.bass).map((n) => ({ time: n.at * beat, long: n.beats * beat, midi: n.midi })), played: 0, score: 0, combo: 0, longest: 0, counts: [0, 0, 0, 0], length: end.time + Math.min(2, end.long) }
}

/** A finger on a lane: takes the first note there that is close enough to the line. */
export function press(s: State, lane: number): Note | null {
  const note = s.notes.find((n) => n.mark === null && n.lane === lane && Math.abs(n.time - s.time) <= WINDOWS[2])
  if (!note) {
    s.combo = 0
    return null
  }
  const off = Math.abs(note.time - s.time)
  const mark = off <= WINDOWS[0] ? 0 : off <= WINDOWS[1] ? 1 : 2
  note.mark = mark
  s.counts[mark]++
  s.combo++
  s.longest = Math.max(s.longest, s.combo)
  s.score += POINTS[mark] + Math.min(50, s.combo)
  return note
}

/** Moves the song on. Returns the notes that went by and the low notes that are due. */
export function step(s: State, dt: number): { missed: Note[]; bass: State['bass'] } {
  s.time += dt
  const missed = s.notes.filter((n) => n.mark === null && n.time < s.time - WINDOWS[2])
  for (const n of missed) {
    n.mark = 3
    s.counts[3]++
    s.combo = 0
  }
  const bass: State['bass'] = []
  while (s.played < s.bass.length && s.bass[s.played]!.time <= s.time) bass.push(s.bass[s.played++]!)
  return { missed, bass }
}
/** 0 to 1: every note perfect is 1. */
export const accuracy = (s: State): number => s.counts.reduce((sum, n, i) => sum + n * (WORTH[i] ?? 0), 0) / s.notes.length
export const over = (s: State): boolean => s.time > s.length + 0.8
