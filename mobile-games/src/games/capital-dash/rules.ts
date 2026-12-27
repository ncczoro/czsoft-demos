import type { Rng } from '../../engine/rng.ts'
import { PLACES, type Place } from './places.ts'

export interface Ask {
  place: Place
  /** Asks for the country instead of the capital. */
  back: boolean
  choices: string[]
  answer: number
}

/** The n-th question: well-known places first, later any of them. Wrong answers come from the same part of the world. */
export function ask(n: number, lang: 'vi' | 'en', rng: Rng, seen: Set<Place>): Ask {
  const pool = PLACES.slice(0, Math.min(PLACES.length, 14 + n * 4)).filter((p) => !seen.has(p))
  if (!pool.length) seen.clear()
  const place = rng.pick(pool.length ? pool : PLACES)
  seen.add(place)
  const back = n > 3 && rng.chance(0.35)
  const capital = (p: Place) => (lang === 'vi' ? p.capitalVi : p.capital)
  const right = back ? place[lang] : capital(place)
  const near = rng.shuffle(PLACES.filter((p) => p !== place && p.region === place.region))
  const far = rng.shuffle(PLACES.filter((p) => p.region !== place.region))
  // The big city that is not the capital is the best wrong answer there is.
  const wrong = [...(back || !place.trap ? [] : [place.trap]), ...[...near, ...far].map((p) => (back ? p[lang] : capital(p)))].slice(0, 3)
  const choices = rng.shuffle([right, ...wrong])
  return { place, back, choices, answer: choices.indexOf(right) }
}
