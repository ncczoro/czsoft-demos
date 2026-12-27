/** Old tunes that belong to everyone: the youngest is from 1824. `C5:2` is the note C5 for two beats. */
export interface Song {
  en: string
  vi: string
  /** Beats a minute. */
  tempo: number
  /** Beats in a bar. */
  bar: number
  tune: string
  /** One low note for each bar or half bar. */
  bass: string
}
const twinkle = 'C4 C4 G4 G4 A4 A4 G4:2 F4 F4 E4 E4 D4 D4 C4:2'
const joy = 'E4 E4 F4 G4 G4 F4 E4 D4 C4 C4 D4 E4'
const jacques = 'C4 D4 E4 C4 C4 D4 E4 C4 E4 F4 G4:2 E4 F4 G4:2 G4:.5 A4:.5 G4:.5 F4:.5 E4 C4 G4:.5 A4:.5 G4:.5 F4:.5 E4 C4 C4 G3 C4:2 C4 G3 C4:2'
const green = 'E5:1.5 F5:.5 E5 D5:2 B4 G4:1.5 A4:.5 B4'
const greenEnd = 'C5:1.5 B4:.5 A4 G#4:1.5 F#4:.5 G#4 A4:3'
const sakura = 'A4 B4 C5 B4 A4 B4:.5 A4:.5 F4:2 E4 C4 E4 F4 E4 E4:.5 C4:.5 B3:2'

export const SONGS: readonly Song[] = [
  { en: 'Twinkle, Twinkle, Little Star', vi: 'Ngôi sao nhỏ lấp lánh', tempo: 112, bar: 4, tune: `${twinkle} G4 G4 F4 F4 E4 E4 D4:2 G4 G4 F4 F4 E4 E4 D4:2 ${twinkle}`, bass: 'C3:2 C3:2 F3:2 C3:2 F3:2 C3:2 G2:2 C3:2 C3:2 F3:2 C3:2 G2:2 C3:2 F3:2 C3:2 G2:2 C3:2 C3:2 F3:2 C3:2 F3:2 C3:2 G2:2 C3:2' },
  { en: 'Frère Jacques', vi: 'Frère Jacques (Kìa con bướm vàng)', tempo: 116, bar: 4, tune: `${jacques} ${jacques}`, bass: 'C3:2 G2:2 '.repeat(16) },
  { en: 'Ode to Joy', vi: 'Khúc ca niềm vui', tempo: 128, bar: 4, tune: `${joy} E4:1.5 D4:.5 D4:2 ${joy} D4:1.5 C4:.5 C4:2 D4 D4 E4 C4 D4 E4:.5 F4:.5 E4 C4 D4 E4:.5 F4:.5 E4 D4 C4 D4 G3:2 ${joy} D4:1.5 C4:.5 C4:2`, bass: 'C3:4 G2:4 C3:4 G2:4 C3:4 G2:4 C3:4 G2:2 C3:2 G2:2 C3:2 G2:2 C3:2 G2:2 C3:2 A2:2 G2:2 C3:4 G2:4 C3:4 G2:2 C3:2' },
  { en: 'Sakura, Sakura', vi: 'Hoa anh đào (Sakura)', tempo: 100, bar: 4, tune: `A4 A4 B4:2 A4 A4 B4:2 ${sakura} ${sakura} A4 A4 B4:2 A4 A4 B4:2 E4 F4 B4:.5 A4:.5 F4 E4:4`, bass: 'A2:4 A2:4 A2:4 F2:4 A2:4 E2:4 A2:4 F2:4 A2:4 E2:4 A2:4 A2:4 F2:4 E2:4' },
  { en: 'Greensleeves', vi: 'Greensleeves (dân ca Anh)', tempo: 162, bar: 3, tune: `C5:2 D5 ${green} C5:2 A4 A4:1.5 G#4:.5 A4 B4:2 G#4 E4:2 A4 C5:2 D5 ${green} ${greenEnd} A4:3 G5:3 G5:1.5 F#5:.5 E5 D5:2 B4 G4:1.5 A4:.5 B4 C5:2 A4 A4:1.5 G#4:.5 A4 B4:2 G#4 E4:3 G5:3 G5:1.5 F#5:.5 E5 D5:2 B4 G4:1.5 A4:.5 B4 ${greenEnd}`, bass: 'A2:3 C3:3 G2:3 G2:3 A2:3 F2:3 E2:3 E2:3 A2:3 C3:3 G2:3 G2:3 A2:3 E2:3 A2:3 A2:3 C3:3 C3:3 G2:3 G2:3 A2:3 F2:3 E2:3 E2:3 C3:3 C3:3 G2:3 G2:3 A2:3 E2:3 A2:3' },
]

const STEP: Record<string, number> = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 }
/** Reads a tune into notes: when each starts and how long it is, in beats. */
export function read(tune: string): { at: number; beats: number; midi: number }[] {
  let at = 0
  return tune.trim().split(/\s+/).map((word) => {
    const [, name, sharp, octave, beats = '1'] = word.match(/^([A-G])(#?)(\d)(?::([\d.]+))?$/)!
    const note = { at, beats: Number(beats), midi: 12 * (Number(octave) + 1) + STEP[name!]! + (sharp ? 1 : 0) }
    at += note.beats
    return note
  })
}
export const pitch = (midi: number): number => 440 * 2 ** ((midi - 69) / 12)
